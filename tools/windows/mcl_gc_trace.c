// mcl_gc_trace.c - diagnostic build: logs all GC SendMessage/RetrieveMessage traffic.
#define _CRT_SECURE_NO_WARNINGS
#include <windows.h>
#include <stdio.h>
#include <stdarg.h>
#include <stdint.h>

static FILE* g_log = NULL;
static CRITICAL_SECTION g_cs;
static void logmsg(const char* fmt, ...) {
    if (!g_log) return;
    EnterCriticalSection(&g_cs);
    va_list ap; va_start(ap, fmt);
    vfprintf(g_log, fmt, ap); fprintf(g_log, "\n"); fflush(g_log);
    va_end(ap);
    LeaveCriticalSection(&g_cs);
}
static void loghex(const char* prefix, const unsigned char* b, unsigned n) {
    char buf[1024]; int p = 0;
    if (n > 300) n = 300;
    for (unsigned i = 0; i < n && p < (int)sizeof(buf) - 4; i++) p += sprintf(buf + p, "%02X ", b[i]);
    buf[p] = 0;
    logmsg("%s len=%u: %s", prefix, n, buf);
}

#define BACKPACK_EXTRA_SLOTS 4700
#define SLOT_OBJECT_LEN 9

typedef int (__fastcall *SendFn)(void* self, void* edx, unsigned msg_type, const void* data, unsigned cub_data);
typedef int (__fastcall *RetrieveFn)(void* self, void* edx, unsigned* msg_type, void* dest, unsigned cub_dest, unsigned* msg_size);
typedef bool (__fastcall *AvailFn)(void* self, void* edx, unsigned* msg_size);
static SendFn g_orig_send = NULL;
static RetrieveFn g_orig_retrieve = NULL;
static AvailFn g_orig_avail = NULL;

static int __fastcall hook_send(void* self, void* edx, unsigned msg_type, const void* data, unsigned cub_data) {
    logmsg("SEND type=0x%08X (low=%u proto=%d) len=%u", msg_type, msg_type & 0x7FFFFFFFu, (msg_type >> 31) & 1, cub_data);
    if (data && cub_data) {
        const unsigned char* b = (const unsigned char*)data;
        unsigned skip = 0;
        if (msg_type & 0x80000000u) {
            if (cub_data >= 8) {
                uint32_t ext = *(const uint32_t*)(b + 4);
                skip = 8 + ext;
                logmsg("  protobuf body starts at %u (ext=%u)", skip, ext);
            }
        } else {
            skip = 12; // GCMsgHdr_t first 4 + GC header... log from after 12 bytes
        }
        if (skip < cub_data) loghex("  DATA", b + skip, cub_data - skip);
        else loghex("  RAW", b, cub_data);
    }
    int r = g_orig_send(self, edx, msg_type, data, cub_data);
    logmsg("SEND -> %d", r);
    return r;
}

static bool __fastcall hook_avail(void* self, void* edx, unsigned* msg_size) {
    bool r = g_orig_avail(self, edx, msg_size);
    if (r && msg_size) *msg_size += 16u;
    return r;
}

static int __fastcall hook_retrieve(void* self, void* edx, unsigned* msg_type, void* dest, unsigned cub_dest, unsigned* msg_size) {
    int res = g_orig_retrieve(self, edx, msg_type, dest, cub_dest, msg_size);
    if (res == 0 && msg_type && msg_size) {
        unsigned mt = *msg_type;
        unsigned sz = *msg_size;
        logmsg("RECV type=0x%08X (low=%u proto=%d) len=%u", mt, mt & 0x7FFFFFFFu, (mt >> 31) & 1, sz);
        if (dest && sz) {
            const unsigned char* b = (const unsigned char*)dest;
            if (mt & 0x80000000u) {
                if (sz >= 8) { uint32_t ext = *(const uint32_t*)(b + 4); logmsg("  protobuf body starts at %u (ext=%u)", 8 + ext, ext); }
            }
            loghex("  DATA", b, sz);
        }
        if ((mt & 0x7FFFFFFFu) == 24u && sz >= 16u && dest) {
            unsigned char* b = (unsigned char*)dest;
            unsigned ext = *(unsigned*)(b + 4);
            if (sz >= 8u + ext + 2u && cub_dest >= sz + SLOT_OBJECT_LEN) {
                unsigned char extra[SLOT_OBJECT_LEN] = { 0x12, 0x07, 0x08, 0x07, 0x12, 0x03, 0x08, 0xDC, 0x24 };
                memcpy(b + sz, extra, SLOT_OBJECT_LEN);
                *msg_size = sz + SLOT_OBJECT_LEN;
                logmsg("injected CSOEconGameAccountClient additional_backpack_slots=%d", BACKPACK_EXTRA_SLOTS);
            }
        }
    } else {
        logmsg("RECV res=%d", res);
    }
    return res;
}

typedef void* (__cdecl *FindIfFn)(unsigned user, const char* version);
typedef unsigned (__cdecl *GetUserFn)(void);

static void install_gc_hook(void) {
    HMODULE s = GetModuleHandleA("steam_api.dll");
    if (!s) { logmsg("steam_api.dll not loaded"); return; }
    FindIfFn find_if = (FindIfFn)GetProcAddress(s, "SteamInternal_FindOrCreateUserInterface");
    GetUserFn get_user = (GetUserFn)GetProcAddress(s, "SteamAPI_GetHSteamUser");
    if (!get_user) get_user = (GetUserFn)GetProcAddress(s, "GetHSteamUser");
    if (!find_if || !get_user) { logmsg("missing exports find_if=%p get_user=%p", find_if, get_user); return; }
    void* gc = NULL;
    for (int i = 0; i < 600; i++) {
        unsigned u = get_user();
        if (u) {
            gc = find_if(u, "SteamGameCoordinator001");
            if (gc) break;
        }
        Sleep(50);
    }
    if (!gc) { logmsg("ISteamGameCoordinator not obtained"); return; }
    void** vtbl = *(void***)gc;
    logmsg("ISteamGameCoordinator=%p vtbl=%p slots: send=%p avail=%p retrieve=%p", gc, vtbl, vtbl[0], vtbl[1], vtbl[2]);
    if (!g_orig_retrieve) {
        g_orig_send = (SendFn)vtbl[0];
        g_orig_retrieve = (RetrieveFn)vtbl[2];
        g_orig_avail = (AvailFn)vtbl[1];
        DWORD old;
        if (VirtualProtect(&vtbl[0], sizeof(void*) * 3, PAGE_READWRITE, &old)) {
            vtbl[0] = (void*)&hook_send;
            vtbl[1] = (void*)&hook_avail;
            vtbl[2] = (void*)&hook_retrieve;
            VirtualProtect(&vtbl[0], sizeof(void*) * 3, old, &old);
            FlushInstructionCache(GetCurrentProcess(), &vtbl[0], sizeof(void*) * 3);
            logmsg("hooked send/avail/retrieve");
        }
    }
}

static DWORD WINAPI init_thread(LPVOID p) {
    (void)p;
    HMODULE c = NULL;
    for (int i = 0; i < 1200; i++) {
        c = GetModuleHandleA("client.dll");
        if (c) break;
        Sleep(25);
    }
    if (!c) { logmsg("client.dll not found"); return 0; }
    Sleep(150);
    unsigned char* base = (unsigned char*)c;
    unsigned char* fn = base + 0x411ec0;
    if (fn[0] == 0x55 && fn[1] == 0x8B && fn[2] == 0xEC && fn[3] == 0x83 && fn[4] == 0xEC && fn[5] == 0x68) {
        DWORD old;
        if (VirtualProtect(fn, 8, PAGE_EXECUTE_READWRITE, &old)) {
            unsigned char patch[5] = { 0xB0, 0x01, 0xC2, 0x04, 0x00 };
            memcpy(fn, patch, 5);
            FlushInstructionCache(GetCurrentProcess(), fn, 5);
            VirtualProtect(fn, 8, old, &old);
            logmsg("patched GetUserData");
        }
    }
    install_gc_hook();
    return 0;
}

BOOL WINAPI DllMain(HINSTANCE h, DWORD reason, LPVOID r) {
    if (reason == DLL_PROCESS_ATTACH) {
        DisableThreadLibraryCalls(h);
        InitializeCriticalSection(&g_cs);
        g_log = fopen("E:\\Team Fortress 2\\mcl_gc_trace.log", "w");
        HANDLE t = CreateThread(NULL, 0, init_thread, NULL, 0, NULL);
        if (t) CloseHandle(t);
    }
    return TRUE;
}
