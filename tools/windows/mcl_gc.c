// mcl_gc.dll - MannCo Legacy client-side GC companion for TF2 2015 (build 2959078).
// Loaded by the launcher (injected by mcl_launch.exe). Does:
//  1) Patches CGCClientJobGetUserData::BYieldingRunJob (store price sheet fetch) -> instant success.
//  2) Hooks ISteamGameCoordinator to emulate the 2015 TF2 GC party/matchmaking flow so the
//     in-game MvM ("Маннёвры") search works:
//       - initial SO cache gets CSOTFParty (type 2003) + CSOEconGameAccountClient (type 6)
//       - k_EMsgGCCreateOrUpdateParty (6233) -> reply (6296) + CSOTFParty Update
//       - after a short "search" -> CSOTFLobby (type 2004) with a server connect address
//       - k_EMsgGCExitMatchmaking (6289) -> back to idle party state
#define _CRT_SECURE_NO_WARNINGS
#include <windows.h>
#include <stdio.h>
#include <stdarg.h>
#include <stdint.h>
#include <string.h>
#include <stdlib.h>
#include <time.h>

typedef uint8_t u8;
typedef uint32_t u32;
typedef uint64_t u64;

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

#define BACKPACK_EXTRA_SLOTS 4700
#define SLOT_OBJECT_LEN 9
#define SO_TYPE_PARTY 2003
#define SO_TYPE_LOBBY 2004
#define SO_EXTRA_ALLOC 2048

typedef int (__fastcall *SendFn)(void* self, void* edx, unsigned msg_type, const void* data, unsigned cub_data);
typedef int (__fastcall *RetrieveFn)(void* self, void* edx, unsigned* msg_type, void* dest, unsigned cub_dest, unsigned* msg_size);
typedef bool (__fastcall *AvailFn)(void* self, void* edx, unsigned* msg_size);
static SendFn g_orig_send = NULL;
static RetrieveFn g_orig_retrieve = NULL;
static AvailFn g_orig_avail = NULL;
static void* g_gc_self = NULL;

/* ------------------------------------------------------------------ */
/* protobuf writer / reader                                           */
/* ------------------------------------------------------------------ */
typedef struct { u8 b[4096]; int n; } Buf;

static void bb_raw(Buf* b, const void* p, int n) {
    if (b->n + n > (int)sizeof(b->b)) return;
    memcpy(b->b + b->n, p, n); b->n += n;
}
static void bb_varint(Buf* b, u64 v) {
    u8 t[10]; int i = 0;
    do { t[i] = (u8)(v & 0x7f); v >>= 7; if (v) t[i] |= 0x80; i++; } while (v);
    bb_raw(b, t, i);
}
static void bb_tag(Buf* b, int f, int w) { bb_varint(b, (u64)((f << 3) | w)); }
static void bb_u32(Buf* b, int f, u32 v) { bb_tag(b, f, 0); bb_varint(b, v); }
static void bb_bool(Buf* b, int f, int v) { bb_u32(b, f, v ? 1u : 0u); }
static void bb_f64(Buf* b, int f, u64 v) { bb_tag(b, f, 1); bb_raw(b, &v, 8); }
static void bb_bytes(Buf* b, int f, const void* p, int n) { bb_tag(b, f, 2); bb_varint(b, (u64)n); bb_raw(b, p, n); }
static void bb_str(Buf* b, int f, const char* s) { bb_bytes(b, f, s, (int)strlen(s)); }

typedef struct { int f, w; u64 v; const u8* p; int len; } PbF;
static int pb_next(const u8** pp, const u8* end, PbF* o) {
    const u8* p = *pp;
    if (p >= end) return 0;
    u64 key = 0; int sh = 0;
    while (p < end) { u8 c = *p++; key |= (u64)(c & 0x7f) << sh; if (c < 0x80) break; sh += 7; if (sh > 63) return 0; }
    o->f = (int)(key >> 3); o->w = (int)(key & 7); o->v = 0; o->p = 0; o->len = 0;
    if (o->w == 0) {
        u64 v = 0; sh = 0;
        while (p < end) { u8 c = *p++; v |= (u64)(c & 0x7f) << sh; if (c < 0x80) break; sh += 7; if (sh > 63) return 0; }
        o->v = v;
    } else if (o->w == 1) {
        if (p + 8 > end) return 0;
        memcpy(&o->v, p, 8); p += 8;
    } else if (o->w == 2) {
        u64 l = 0; sh = 0;
        while (p < end) { u8 c = *p++; l |= (u64)(c & 0x7f) << sh; if (c < 0x80) break; sh += 7; if (sh > 63) return 0; }
        if (l > (u64)(end - p)) return 0;
        o->p = p; o->len = (int)l; p += l;
    } else if (o->w == 5) {
        if (p + 4 > end) return 0;
        memcpy(&o->v, p, 4); p += 4;
    } else return 0;
    *pp = p; return 1;
}

/* ------------------------------------------------------------------ */
/* fake incoming GC queue                                             */
/* ------------------------------------------------------------------ */
typedef struct { u32 type; u8* data; u32 len; } FakeMsg;
static FakeMsg g_q[48];
static int g_qh = 0, g_qt = 0, g_qn = 0;
static u64 g_steamid = 0;
static u32 g_version = 1;

static void queue_push_ex(u32 lowtype, const u8* body, int blen, u64 job_target) {
    if (g_steamid == 0) { logmsg("queue_push: no steamid yet, dropping type %u", lowtype); return; }
    if (job_target != ~(u64)0) {
        const char* jm = getenv("MCL_JOB_MODE");
        if (jm && jm[0] == 'J') {
            /* Raw legacy-style job reply frame (see analysis of client.dll GC pump):
               [u16 eMsg][u32 key_lo][u32 key_hi][u32 p2_lo][u32 p2_hi][protobuf body] */
            int total = 18 + blen;
            u8* m = (u8*)malloc(total);
            if (!m) return;
            u32 k = (u32)job_target, z = 0;
            m[0] = (u8)(lowtype & 0xff); m[1] = (u8)((lowtype >> 8) & 0xff);
            memcpy(m + 2, &k, 4); memcpy(m + 6, &z, 4);
            memcpy(m + 10, &k, 4); memcpy(m + 14, &z, 4);
            memcpy(m + 18, body, blen);
            if (g_qn >= 48) { free(g_q[g_qh].data); g_qh = (g_qh + 1) % 48; g_qn--; }
            g_q[g_qt].type = lowtype | 0x80000000u; g_q[g_qt].data = m; g_q[g_qt].len = (u32)total;
            g_qt = (g_qt + 1) % 48; g_qn++;
            logmsg("Q+ rawJ type=%u len=%d job=%llu (q=%d)", lowtype, total, (unsigned long long)job_target, g_qn);
            return;
        }
    }
    u8 h[32]; int hlen = 0;
    if (job_target != ~(u64)0) {
        /* Direct reply to a waiting job. GCSDK keys coroutine jobs by a 64-bit pair
           (hdr.source32, hdr.target32); variant chosen via MCL_JOB_MODE for testing. */
        const char* jm = getenv("MCL_JOB_MODE");
        char mode = (jm && jm[0]) ? jm[0] : 'D';
        u64 z = 0, neg = ~(u64)0;
        if (mode == 'A') {
            h[hlen++] = 0x51; memcpy(h + hlen, &neg, 8); hlen += 8;
            h[hlen++] = 0x59; memcpy(h + hlen, &job_target, 8); hlen += 8;
        } else if (mode == 'B') {
            h[hlen++] = 0x51; memcpy(h + hlen, &job_target, 8); hlen += 8;
        } else if (mode == 'C') {
            h[hlen++] = 0x51; memcpy(h + hlen, &job_target, 8); hlen += 8;
            h[hlen++] = 0x59; memcpy(h + hlen, &job_target, 8); hlen += 8;
        } else if (mode == 'E') {
            h[hlen++] = 0x59; memcpy(h + hlen, &job_target, 8); hlen += 8;
        } else if (mode == 'F') {
            h[hlen++] = 0x59; memcpy(h + hlen, &job_target, 8); hlen += 8;
        } else if (mode == 'G') {
            h[hlen++] = 0x09; memcpy(h + hlen, &g_steamid, 8); hlen += 8;
            h[hlen++] = 0x10; h[hlen++] = 0x01;
            h[hlen++] = 0x18; h[hlen++] = 0xB8; h[hlen++] = 0x03;
            h[hlen++] = 0x59; memcpy(h + hlen, &job_target, 8); hlen += 8;
        } else if (mode == 'H') {
            h[hlen++] = 0x09; memcpy(h + hlen, &g_steamid, 8); hlen += 8;
            h[hlen++] = 0x10; h[hlen++] = 0x01;
            h[hlen++] = 0x18; h[hlen++] = 0xB8; h[hlen++] = 0x03;
            h[hlen++] = 0x59; memcpy(h + hlen, &job_target, 8); hlen += 8;
            h[hlen++] = 0x51; memcpy(h + hlen, &z, 8); hlen += 8;
        } else if (mode == 'I') {
            /* field10 = job, field11 = explicit 0 */
            h[hlen++] = 0x51; memcpy(h + hlen, &job_target, 8); hlen += 8;
            h[hlen++] = 0x59; memcpy(h + hlen, &z, 8); hlen += 8;
        } else { /* D: source=0, target=job */
            h[hlen++] = 0x51; memcpy(h + hlen, &z, 8); hlen += 8;
            h[hlen++] = 0x59; memcpy(h + hlen, &job_target, 8); hlen += 8;
        }
    } else {
        h[hlen++] = 0x09; memcpy(h + hlen, &g_steamid, 8); hlen += 8;
        h[hlen++] = 0x10; h[hlen++] = 0x01;
        h[hlen++] = 0x18; h[hlen++] = 0xB8; h[hlen++] = 0x03;
        h[hlen++] = 0x51; memset(h + hlen, 0xFF, 8); hlen += 8;
        h[hlen++] = 0x59; memset(h + hlen, 0xFF, 8); hlen += 8;
    }
    int total = 8 + hlen + blen;
    u8* m = (u8*)malloc(total);
    if (!m) return;
    u32 t = lowtype | 0x80000000u; u32 ext = (u32)hlen;
    memcpy(m, &t, 4); memcpy(m + 4, &ext, 4);
    memcpy(m + 8, h, hlen);
    memcpy(m + 8 + hlen, body, blen);
    if (lowtype == 6296u) { char hx[3*48+1]; int hp2=0; for (int hi=0; hi<44 && hi<total; hi++) hp2 += sprintf(hx+hp2, "%02X ", m[hi]); logmsg("frame6296: %s", hx); }
    if (g_qn >= 48) { free(g_q[g_qh].data); g_qh = (g_qh + 1) % 48; g_qn--; }
    g_q[g_qt].type = lowtype; g_q[g_qt].data = m; g_q[g_qt].len = (u32)total;
    g_qt = (g_qt + 1) % 48; g_qn++;
    logmsg("Q+ type=%u len=%d job=%llu (q=%d)", lowtype, total, (unsigned long long)job_target, g_qn);
}
static void queue_push(u32 lowtype, const u8* body, int blen) {
    queue_push_ex(lowtype, body, blen, ~(u64)0);
}

/* ------------------------------------------------------------------ */
/* party / matchmaking state                                          */
/* ------------------------------------------------------------------ */
static int g_party_exists = 0;
static int g_party_created = 0;
static int g_lobby_created = 0;
static u64 g_party_id = 0;
static u64 g_lobby_id = 0;
static u64 g_match_id = 0;
static int g_party_state = 0;       /* 0 UI, 1 FINDING_MATCH, 2 IN_MATCH */
static DWORD g_match_at = 0;
static DWORD g_lobby_run_at = 0;
static int g_lobby_state = 0;       /* 0 none, 1 SERVERASSIGN, 2 RUN */
static int g_mode = 0;              /* TF_MatchmakingMode: 1 quickplay, 2 TOBOR(MvM), 3 ladder */
static int g_wizard_step = 0;
static int g_play_brag = 0, g_late_join = 0, g_qp_type = 0, g_ladder_type = 0;
static char g_mvm_tour[80] = "";
static char g_missions[16][80];
static int g_nmissions = 0;
static int g_owns_ticket = 0;
static char g_map_name[64] = "mvm_mannworks";
static char g_mission_name[80] = "mvm_mannworks_advanced";
static char g_tour_name[80] = "";
static char g_connect[64] = "178.20.46.39:27118";
static int g_lobby_type = 0;        /* 0 MATCH, 1 PRACTICE */

static void build_party_body(Buf* full) {
    bb_varint(full, (u64)((1 << 3) | 0)); bb_varint(full, g_party_id);
    bb_f64(full, 2, g_steamid);
    bb_f64(full, 3, g_steamid);
    {
        Buf mem = {0};
        bb_bool(&mem, 2, g_owns_ticket);
        bb_bool(&mem, 5, 0);
        bb_bool(&mem, 8, 0);
        bb_bool(&mem, 9, g_mode == 3 ? 1 : 0);
        bb_bool(&mem, 10, 1);
        bb_bytes(full, 13, mem.b, mem.n);
    }
    bb_u32(full, 6, (u32)g_party_state);
    bb_u32(full, 29, (u32)g_wizard_step);
    if (g_party_state != 0) {
        bb_u32(full, 7, (u32)time(NULL));
        bb_u32(full, 10, 1);
    }
    if (g_party_state == 2 && g_lobby_id) bb_f64(full, 27, g_lobby_id);
    bb_u32(full, 30, (u32)g_mode);
    bb_bool(full, 23, g_late_join);
    if (g_mvm_tour[0]) bb_str(full, 32, g_mvm_tour);
    for (int i = 0; i < g_nmissions; i++) bb_str(full, 31, g_missions[i]);
    bb_bool(full, 26, g_play_brag);
    bb_u32(full, 28, (u32)g_qp_type);
    bb_u32(full, 33, (u32)g_ladder_type);
}

static void build_lobby_body(Buf* lobby) {
    bb_varint(lobby, (u64)((1 << 3) | 0)); bb_varint(lobby, g_lobby_id);
    {
        Buf mem = {0};
        bb_f64(&mem, 1, g_steamid);
        bb_u32(&mem, 3, 0);           /* TF_GC_TEAM_DEFENDERS */
        bb_u32(&mem, 13, 3);          /* CONNECTED */
        bb_str(&mem, 6, "MannCoPlayer");
        bb_u32(&mem, 11, 1);          /* ready_state ACCEPTED */
        bb_varint(&mem, (u64)((12 << 3) | 0)); bb_varint(&mem, g_party_id);
        bb_bool(&mem, 14, 0);
        bb_u32(&mem, 15, 0);
        bb_bytes(lobby, 2, mem.b, mem.n);
    }
    bb_f64(lobby, 11, g_steamid);
    bb_f64(lobby, 6, 0);              /* server_id */
    bb_u32(lobby, 4, g_lobby_state == 2 ? 2u : 6u);  /* RUN / SERVERASSIGN */
    bb_str(lobby, 5, g_connect);
    bb_u32(lobby, 12, (u32)g_lobby_type);
    bb_bool(lobby, 13, 0);
    if (g_map_name[0]) bb_str(lobby, 38, g_map_name);
    if (g_mission_name[0]) bb_str(lobby, 39, g_mission_name);
    bb_u32(lobby, 41, 0);
    if (g_tour_name[0]) bb_str(lobby, 42, g_tour_name);
    bb_u32(lobby, 30, (u32)g_match_id);
    bb_bool(lobby, 31, 1);
    bb_u32(lobby, 22, 0);
    bb_u32(lobby, 25, 0);
}

/* append "12 <len> 08 <type_id> 12 <len2> <data>" (a CMsgSOCacheSubscribed.objects entry) */
static int append_so_entry(u8* out, int n, int cap, u32 type_id, const u8* data, int len) {
    Buf e = {0};
    bb_u32(&e, 1, type_id);
    bb_bytes(&e, 2, data, len);
    u8 tmp[10]; int tn = 0; u64 v = (u64)e.n;
    do { tmp[tn] = (u8)(v & 0x7f); v >>= 7; if (v) tmp[tn] |= 0x80; tn++; } while (v);
    if (n + 1 + tn + e.n > cap) return n;
    out[n++] = 0x12;
    memcpy(out + n, tmp, tn); n += tn;
    memcpy(out + n, e.b, e.n); n += e.n;
    return n;
}

/* k_ESOMsg_Create(21) / Update(22) / Destroy(23) with CMsgSOSingleObject */
static void push_so(u32 op, u32 type_id, const u8* obj, int objlen) {
    Buf so = {0};
    bb_f64(&so, 1, g_steamid);
    bb_u32(&so, 2, type_id);
    bb_bytes(&so, 3, obj, objlen);
    bb_f64(&so, 4, g_version++);
    queue_push(op, so.b, so.n);
}

static void push_party_so(void) {
    Buf pb = {0};
    build_party_body(&pb);
    push_so(g_party_created ? 22u : 21u, SO_TYPE_PARTY, pb.b, pb.n);   /* Create(21) / Update(22) */
    g_party_created = 1;
    logmsg("party SO update: id=%llu state=%d wizard=%d mode=%d tour=%s missions=%d",
           (unsigned long long)g_party_id, g_party_state, g_wizard_step, g_mode, g_mvm_tour, g_nmissions);
}

static void destroy_party_so(void) {
    if (!g_party_exists) return;
    Buf key = {0};
    bb_varint(&key, (u64)((1 << 3) | 0)); bb_varint(&key, g_party_id);
    push_so(23, SO_TYPE_PARTY, key.b, key.n);
    logmsg("party SO destroy id=%llu", (unsigned long long)g_party_id);
    g_party_exists = 0; g_party_created = 0; g_party_state = 0;
}

static void push_lobby_so(void) {
    Buf lb = {0};
    build_lobby_body(&lb);
    push_so(g_lobby_created ? 22u : 21u, SO_TYPE_LOBBY, lb.b, lb.n);
    g_lobby_created = 1;
    logmsg("lobby SO update: id=%llu state=%d connect=%s map=%s mission=%s",
           (unsigned long long)g_lobby_id, g_lobby_state, g_connect, g_map_name, g_mission_name);
}

static void destroy_lobby_so(void) {
    if (!g_lobby_id) return;
    Buf key = {0};
    bb_u32(&key, 1, (u32)g_lobby_id);
    push_so(23, SO_TYPE_LOBBY, key.b, key.n);
    logmsg("lobby SO destroy id=%llu", (unsigned long long)g_lobby_id);
    g_lobby_id = 0; g_lobby_state = 0; g_lobby_created = 0;
}

static int ci_contains(const char* hay, const char* needle) {
    if (!hay || !needle) return 0;
    size_t nl = strlen(needle);
    if (!nl) return 1;
    for (const char* p = hay; *p; p++) {
        size_t i = 0;
        while (i < nl && p[i] && (p[i] | 0x20) == (needle[i] | 0x20)) i++;
        if (i == nl) return 1;
    }
    return 0;
}

static void choose_server(void) {
    const char* sel = g_missions[0];
    for (int i = 0; i < g_nmissions; i++) {
        if (ci_contains(g_missions[i], "coaltown")) { sel = g_missions[i]; break; }
    }
    for (int i = 0; i < g_nmissions; i++) {
        if (ci_contains(g_missions[i], "mannhattan")) { sel = g_missions[i]; break; }
    }
    if (ci_contains(sel, "coaltown")) {
        strcpy(g_map_name, "mvm_coaltown"); strcpy(g_connect, "178.20.46.39:27131");
    } else if (ci_contains(sel, "mannhattan")) {
        strcpy(g_map_name, "mvm_mannhattan"); strcpy(g_connect, "178.20.46.39:27132");
    } else {
        strcpy(g_map_name, "mvm_mannworks"); strcpy(g_connect, "178.20.46.39:27118");
    }
    strncpy(g_mission_name, sel[0] ? sel : "mvm_mannworks_advanced", sizeof(g_mission_name) - 1);
    g_mission_name[sizeof(g_mission_name) - 1] = 0;
    if (g_mvm_tour[0]) { strncpy(g_tour_name, g_mvm_tour, sizeof(g_tour_name) - 1); g_tour_name[sizeof(g_tour_name)-1]=0; }
    else strcpy(g_tour_name, g_mode == 2 ? "tour_advanced1" : "");
    logmsg("choose_server: sel=%s -> map=%s connect=%s tour=%s", sel, g_map_name, g_connect, g_tour_name);
}

static u64 g_req_job = ~(u64)0;
static void send_party_reply(u32 result, const char* msg, int wizard) {
    Buf b = {0};
    bb_u32(&b, 1, result);
    if (msg && msg[0]) bb_str(&b, 2, msg); else bb_bytes(&b, 2, "", 0);
    bb_u32(&b, 3, (u32)wizard);
    queue_push_ex(6296, b.b, b.n, g_req_job);       /* k_EMsgGCCreateOrUpdatePartyReply */
    logmsg("-> CreateOrUpdatePartyReply result=%u wizard=%d job_target=%llu", result, wizard, (unsigned long long)g_req_job);
}

static void handle_create_or_update(const u8* data, unsigned len) {
    if (len < 16) return;
    u32 ext = *(const u32*)(data + 4);
    if (8 + ext > (int)len) return;
    g_req_job = ~(u64)0;
    {
        const u8* hp = data + 8; const u8* he = data + 8 + ext; PbF hf;
        while (pb_next(&hp, he, &hf)) {
            if (hf.f == 10 && hf.v != ~(u64)0) g_req_job = hf.v;
        }
    }
    { char hx[3*64+1]; int hp2=0; for (unsigned hi=0; hi<8+ext && hi<len && hi<56; hi++) hp2 += sprintf(hx+hp2, "%02X ", data[hi]); logmsg("req6233 hdr(%u): %s", ext, hx); }
    const u8* p = data + 8 + ext; const u8* end = data + len;
    int wizard = -1, mode = g_mode, brag = 0, late = 0, qp = 0, ladder = 0, lobby = 0;
    char tour[80] = ""; char missions[16][80]; int nm = 0;
    PbF f;
    while (pb_next(&p, end, &f)) {
        if (f.f == 1 && f.w == 2) {
            const u8* sp = f.p; const u8* se = f.p + f.len; PbF sf;
            while (pb_next(&sp, se, &sf)) {
                if (sf.f == 5) late = (int)sf.v;
                else if (sf.f == 6) brag = (int)sf.v;
                else if (sf.f == 7) mode = (int)sf.v;
                else if (sf.f == 8) qp = (int)sf.v;
                else if (sf.f == 9 && sf.w == 2 && nm < 16) {
                    int n = sf.len < 79 ? sf.len : 79; memcpy(missions[nm], sf.p, n); missions[nm][n] = 0; nm++;
                } else if (sf.f == 10 && sf.w == 2) {
                    int n = sf.len < 79 ? sf.len : 79; memcpy(tour, sf.p, n); tour[n] = 0;
                } else if (sf.f == 11) ladder = (int)sf.v;
            }
        } else if (f.f == 5) wizard = (int)f.v;
        else if (f.f == 3) lobby = 1;
    }
    EnterCriticalSection(&g_cs);
    g_mode = mode; g_play_brag = brag; g_late_join = late; g_qp_type = qp; g_ladder_type = ladder;
    strncpy(g_mvm_tour, tour, sizeof(g_mvm_tour) - 1); g_mvm_tour[sizeof(g_mvm_tour) - 1] = 0;
    g_nmissions = nm; for (int i = 0; i < nm; i++) { strncpy(g_missions[i], missions[i], 79); g_missions[i][79]=0; }
    g_owns_ticket = brag || (mode == 2);
    if (wizard < 0) wizard = 0;
    g_wizard_step = wizard;
    logmsg("<- CreateOrUpdateParty: mode=%d wizard=%d tour=%s missions=%d brag=%d late=%d",
           mode, wizard, g_mvm_tour, nm, brag, late);
    if (!g_party_exists) {
        g_party_exists = 1; g_party_created = 0;
        g_party_id = ((u64)GetCurrentProcessId() << 32) | (0x4D434C01ull + (u64)(GetTickCount() & 0xfff));
    }
    if (mode == 2 || mode == 3) {
        if (wizard == 5) {
            if (lobby) destroy_lobby_so();
            g_party_state = 1;
            g_match_at = GetTickCount() + 4500;
            push_party_so();
            send_party_reply(0, "", wizard);
        } else {
            g_party_state = 0;
            if (lobby) destroy_lobby_so();
            push_party_so();
            send_party_reply(0, "", wizard);
        }
    } else {
        g_party_state = 0;
        push_party_so();
        send_party_reply(0, "", wizard);
    }
    LeaveCriticalSection(&g_cs);
}

static void handle_exit_matchmaking(void) {
    EnterCriticalSection(&g_cs);
    logmsg("<- ExitMatchmaking (party_state=%d)", g_party_state);
    if (g_lobby_id) destroy_lobby_so();
    g_party_state = 0;
    g_wizard_step = 0;
    destroy_party_so();
    LeaveCriticalSection(&g_cs);
}

static int matchmaking_tick(void) {
    DWORD now = GetTickCount();
    int pushed = 0;
    EnterCriticalSection(&g_cs);
    if (g_party_state == 1 && (long)(now - g_match_at) >= 0) {
        choose_server();
        g_lobby_id = ((u64)GetCurrentProcessId() << 32) | 0x4C4F4201ull;
        g_match_id = ((u64)GetCurrentProcessId() << 20) | 0x12345ull;
        g_lobby_state = 1;
        g_lobby_type = g_mode == 2 ? 0 : 1;
        g_party_state = 2;
        push_lobby_so();
        push_party_so();
        g_lobby_run_at = now + 1500;
        pushed = 1;
    } else if (g_party_state == 2 && g_lobby_state == 1 && (long)(now - g_lobby_run_at) >= 0) {
        g_lobby_state = 2;
        push_lobby_so();
        pushed = 1;
    }
    LeaveCriticalSection(&g_cs);
    return pushed;
}

/* GSE only wakes the game's GC pump (GCMessageAvailable callback) when its own incoming
   queue gets a message. Nudge GSE with a MOTD request so it pushes a (harmless) empty
   MOTD reply; the client then polls RetrieveMessage and drains our fake queue first. */
static void wake_game(void) {
    if (!g_gc_self || !g_orig_send || g_steamid == 0) return;
    u8 buf[64];
    memset(buf, 0, sizeof(buf));
    u32 t = 1012;
    memcpy(buf, &t, 4);
    memcpy(buf + 4, &g_steamid, 8);
    g_orig_send(g_gc_self, NULL, 1012, buf, 36);
    logmsg("wake_game: nudged GSE");
}

/* ------------------------------------------------------------------ */
/* ISteamGameCoordinator hooks                                        */
/* ------------------------------------------------------------------ */
static int __fastcall hook_send(void* self, void* edx, unsigned msg_type, const void* data, unsigned cub_data) {
    u32 low = msg_type & 0x7FFFFFFFu;
    int proto = (msg_type >> 31) & 1;
    if (proto && low == 6233u) { handle_create_or_update((const u8*)data, cub_data); wake_game(); return 0; }
    if (proto && low == 6289u) { handle_exit_matchmaking(); wake_game(); return 0; }
    if (proto && low == 6270u) { logmsg("<- ReadyUp len=%u", cub_data); return 0; }
    if (proto && low == 6235u) { logmsg("<- AbandonCurrentGame"); handle_exit_matchmaking(); wake_game(); return 0; }
    logmsg("SEND type=0x%08X (low=%u proto=%d) len=%u", msg_type, low, proto, cub_data);
    return g_orig_send(self, edx, msg_type, data, cub_data);
}

static bool __fastcall hook_avail(void* self, void* edx, unsigned* msg_size) {
    EnterCriticalSection(&g_cs);
    if (g_qn > 0) {
        if (msg_size) *msg_size = g_q[g_qh].len;
        LeaveCriticalSection(&g_cs);
        return true;
    }
    LeaveCriticalSection(&g_cs);
    bool r = g_orig_avail(self, edx, msg_size);
    if (r && msg_size) *msg_size += SO_EXTRA_ALLOC;
    return r;
}

static int __fastcall hook_retrieve(void* self, void* edx, unsigned* msg_type, void* dest, unsigned cub_dest, unsigned* msg_size) {
    EnterCriticalSection(&g_cs);
    if (g_qn > 0) {
        FakeMsg* m = &g_q[g_qh];
        if (cub_dest < m->len) { LeaveCriticalSection(&g_cs); return 2; }
        memcpy(dest, m->data, m->len);
        if (msg_type) *msg_type = m->type;
        if (msg_size) *msg_size = m->len;
        free(m->data); m->data = NULL;
        g_qh = (g_qh + 1) % 48; g_qn--;
        LeaveCriticalSection(&g_cs);
        return 0;
    }
    LeaveCriticalSection(&g_cs);

    int res = g_orig_retrieve(self, edx, msg_type, dest, cub_dest, msg_size);
    if (res == 0 && msg_type && msg_size && dest) {
        unsigned mt = *msg_type, sz = *msg_size;
        const u8* b = (const u8*)dest;
        if (g_steamid == 0 && sz >= 17 && b[8] == 0x09) {
            memcpy(&g_steamid, b + 9, 8);
            logmsg("captured steamid=%llu", (unsigned long long)g_steamid);
        }
        if (!(mt & 0x80000000u) || ((mt & 0x7FFFFFFFu) != 4004u && (mt & 0x7FFFFFFFu) != 24u && (mt & 0x7FFFFFFFu) != 1013u)) {
            logmsg("RECV type=0x%08X (low=%u) len=%u", mt, mt & 0x7FFFFFFFu, sz);
        }
        if ((mt & 0x7FFFFFFFu) == 24u) {
            /* k_ESOMsg_CacheSubscribed: append CSOEconGameAccountClient (6) + CSOTFParty (2003) */
            unsigned ext = (sz >= 8) ? *(const unsigned*)(b + 4) : 0;
            if (sz >= 8u + ext + 2u) {
                u8* out = (u8*)dest;
                int n = (int)sz;
                unsigned char extra[SLOT_OBJECT_LEN] = { 0x12, 0x07, 0x08, 0x06, 0x12, 0x03, 0x08, 0xDC, 0x24 };
                if (!getenv("MCL_NO_INJECT") && cub_dest >= (unsigned)(n + SLOT_OBJECT_LEN)) {
                    memcpy(out + n, extra, SLOT_OBJECT_LEN);
                    n += SLOT_OBJECT_LEN;
                    logmsg("injected account client (type 6) slots=%d", BACKPACK_EXTRA_SLOTS);
                }
                /* party object (state UI) in the initial cache */
                EnterCriticalSection(&g_cs);
                if (g_party_exists && g_party_id != 0) {
                    Buf pb = {0};
                    build_party_body(&pb);
                    int n2 = append_so_entry(out, n, (int)cub_dest, SO_TYPE_PARTY, pb.b, pb.n);
                    if (n2 > n) { n = n2; logmsg("injected party SO (type %d) into initial cache", SO_TYPE_PARTY); }
                }
                LeaveCriticalSection(&g_cs);
                *msg_size = (unsigned)n;
            }
        }
    }
    return res;
}

/* ------------------------------------------------------------------ */
/* client.dll patches + init                                          */
/* ------------------------------------------------------------------ */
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
            if (gc) { if (i > 0) logmsg("steam user=%u after %d waits", u, i); break; }
        }
        Sleep(50);
    }
    if (!gc) { logmsg("ISteamGameCoordinator not obtained"); return; }
    g_gc_self = gc;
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
        } else {
            logmsg("VirtualProtect(vtable) failed %lu", GetLastError());
        }
    }
}

static void patch_pattern(unsigned char* base, unsigned int rva, const unsigned char* expect, const unsigned char* repl, int n, const char* name) {
    unsigned char* p = base + rva;
    if (memcmp(p, expect, n) != 0) {
        logmsg("pattern mismatch for %s at rva 0x%X: %02X %02X %02X %02X %02X", name, rva, p[0], p[1], p[2], p[3], p[4]);
        return;
    }
    DWORD old;
    if (VirtualProtect(p, n, PAGE_EXECUTE_READWRITE, &old)) {
        memcpy(p, repl, n);
        FlushInstructionCache(GetCurrentProcess(), p, n);
        VirtualProtect(p, n, old, &old);
        logmsg("patched %s at rva 0x%X", name, rva);
    } else {
        logmsg("VirtualProtect(%s) failed %lu", name, GetLastError());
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
    logmsg("client.dll base=%p fn=%p bytes=%02X %02X %02X %02X %02X %02X %02X %02X",
           base, fn, fn[0], fn[1], fn[2], fn[3], fn[4], fn[5], fn[6], fn[7]);
    if (fn[0] == 0x55 && fn[1] == 0x8B && fn[2] == 0xEC && fn[3] == 0x83 && fn[4] == 0xEC && fn[5] == 0x68) {
        DWORD old;
        if (VirtualProtect(fn, 8, PAGE_EXECUTE_READWRITE, &old)) {
            unsigned char patch[5] = { 0xB0, 0x01, 0xC2, 0x04, 0x00 };
            memcpy(fn, patch, 5);
            FlushInstructionCache(GetCurrentProcess(), fn, 5);
            VirtualProtect(fn, 8, old, &old);
            logmsg("patched CGCClientJobGetUserData::BYieldingRunJob -> instant success");
        } else logmsg("VirtualProtect failed %lu", GetLastError());
    } else {
        logmsg("unexpected function bytes, no patch applied");
    }
    {
        const unsigned char cmp40[3] = { 0x83, 0xFB, 0x28 };
        const unsigned char cmp100[3] = { 0x83, 0xFB, 0x64 };
        patch_pattern(base, 0x3DA836, cmp40, cmp100, 3, "CBackpackPanel max pages (cmp ebx,40)");
        patch_pattern(base, 0x3DA8E0, cmp40, cmp100, 3, "CBackpackPanel page loop (cmp ebx,40)");
        const unsigned char cap2000[5] = { 0xB8, 0xD0, 0x07, 0x00, 0x00 };
        const unsigned char cap5000[5] = { 0xB8, 0x88, 0x13, 0x00, 0x00 };
        patch_pattern(base, 0x3CB0A6, cap2000, cap5000, 5, "GetMaxItemCount clamp (2000 -> 5000)");
    }
    install_gc_hook();
    for (;;) {
        Sleep(50);
        if (matchmaking_tick()) wake_game();
    }
    return 0;
}

BOOL WINAPI DllMain(HINSTANCE h, DWORD reason, LPVOID r) {
    if (reason == DLL_PROCESS_ATTACH) {
        DisableThreadLibraryCalls(h);
        InitializeCriticalSection(&g_cs);
        g_log = fopen("E:\\Team Fortress 2\\mcl_gc.log", "w");
        HANDLE t = CreateThread(NULL, 0, init_thread, NULL, 0, NULL);
        if (t) CloseHandle(t);
    }
    return TRUE;
}
