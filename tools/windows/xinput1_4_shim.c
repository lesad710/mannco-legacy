/* MannCo Legacy: compatibility shim for Windows 7.
 * Goldberg's steam_api.dll links xinput1_4.dll by ordinal (2, 3) for gamepad support;
 * Windows 7 only ships xinput1_3.dll, so this stub lets the game load without gamepads.
 */
#include <windows.h>

typedef struct {
    WORD wButtons;
    BYTE bLeftTrigger;
    BYTE bRightTrigger;
    SHORT sThumbLX, sThumbLY, sThumbRX, sThumbRY;
} XINPUT_GAMEPAD;

typedef struct { DWORD dwPacketNumber; XINPUT_GAMEPAD Gamepad; } XINPUT_STATE;
typedef struct { BYTE Type; BYTE SubType; WORD Flags; XINPUT_GAMEPAD Gamepad; } XINPUT_CAPABILITIES;
typedef struct { BYTE BatteryType; BYTE BatteryLevel; } XINPUT_BATTERY_INFORMATION;
typedef struct { WORD wButtons; BYTE bLeftTrigger; BYTE bRightTrigger; SHORT sThumbLX; SHORT sThumbLY; SHORT sThumbRX; SHORT sThumbRY; DWORD dwPaddingReserved; } XINPUT_KEYSTROKE;

HINSTANCE g_self;

BOOL WINAPI DllMain(HINSTANCE hinst, DWORD reason, LPVOID reserved) {
    (void)reserved;
    if (reason == DLL_PROCESS_ATTACH) {
        g_self = hinst;
        DisableThreadLibraryCalls(hinst);
    }
    return TRUE;
}

DWORD WINAPI XInputGetState(DWORD index, XINPUT_STATE *state) {
    (void)index;
    if (state) ZeroMemory(state, sizeof(*state));
    return ERROR_DEVICE_NOT_CONNECTED;
}

DWORD WINAPI XInputSetState(DWORD index, void *vibration) {
    (void)index; (void)vibration;
    return ERROR_DEVICE_NOT_CONNECTED;
}

DWORD WINAPI XInputGetCapabilities(DWORD index, DWORD flags, XINPUT_CAPABILITIES *caps) {
    (void)index; (void)flags;
    if (caps) ZeroMemory(caps, sizeof(*caps));
    return ERROR_DEVICE_NOT_CONNECTED;
}

void WINAPI XInputEnable(BOOL enable) { (void)enable; }

DWORD WINAPI XInputGetBatteryInformation(DWORD index, BYTE dev_type, XINPUT_BATTERY_INFORMATION *bat) {
    (void)index; (void)dev_type;
    if (bat) ZeroMemory(bat, sizeof(*bat));
    return ERROR_DEVICE_NOT_CONNECTED;
}

DWORD WINAPI XInputGetKeystroke(DWORD index, DWORD flags, XINPUT_KEYSTROKE *keystroke) {
    (void)index; (void)flags;
    if (keystroke) ZeroMemory(keystroke, sizeof(*keystroke));
    return ERROR_DEVICE_NOT_CONNECTED;
}

DWORD WINAPI XInputGetAudioDeviceIds(DWORD index, LPWSTR render, UINT *rc, LPWSTR capture, UINT *cc) {
    (void)index; (void)render; (void)capture;
    if (rc) *rc = 0;
    if (cc) *cc = 0;
    return ERROR_DEVICE_NOT_CONNECTED;
}

DWORD WINAPI XInputGetDSoundAudioDeviceGuids(DWORD index, GUID *render, GUID *capture) {
    (void)index;
    if (render) ZeroMemory(render, sizeof(*render));
    if (capture) ZeroMemory(capture, sizeof(*capture));
    return ERROR_DEVICE_NOT_CONNECTED;
}
