// mcl_launch.exe - MannCo Legacy game launcher helper.
// Placed next to hl2.exe. Launches hl2.exe suspended, injects mcl_gc.dll from the same
// folder, then resumes the game. Usage: mcl_launch.exe [game args...]
#define _CRT_SECURE_NO_WARNINGS
#include <windows.h>
#include <stdio.h>
#include <string.h>

int main(int argc, char** argv) {
    char own[MAX_PATH] = {0};
    GetModuleFileNameA(NULL, own, MAX_PATH);
    char* slash = strrchr(own, '\\');
    if (slash) *slash = 0;
    char exe[MAX_PATH], dll[MAX_PATH];
    sprintf(exe, "%s\\hl2.exe", own);
    sprintf(dll, "%s\\mcl_gc.dll", own);

    char cmd[4096];
    sprintf(cmd, "\"%s\"", exe);
    for (int i = 1; i < argc; i++) { strcat(cmd, " "); strcat(cmd, argv[i]); }

    STARTUPINFOA si; memset(&si, 0, sizeof(si)); si.cb = sizeof(si);
    PROCESS_INFORMATION pi; memset(&pi, 0, sizeof(pi));
    if (!CreateProcessA(exe, cmd, NULL, NULL, FALSE, CREATE_SUSPENDED, NULL, own, &si, &pi)) {
        fprintf(stderr, "CreateProcess failed: %lu\n", GetLastError());
        return 1;
    }
    size_t dlen = strlen(dll) + 1;
    void* remote = VirtualAllocEx(pi.hProcess, NULL, dlen, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (remote && WriteProcessMemory(pi.hProcess, remote, dll, dlen, NULL)) {
        FARPROC ll = GetProcAddress(GetModuleHandleA("kernel32.dll"), "LoadLibraryA");
        HANDLE th = CreateRemoteThread(pi.hProcess, NULL, 0, (LPTHREAD_START_ROUTINE)ll, remote, 0, NULL);
        if (th) { WaitForSingleObject(th, 10000); CloseHandle(th); }
    }
    ResumeThread(pi.hThread);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    return 0;
}
