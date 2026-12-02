// Includes
#include <errhandlingapi.h>
#include <handleapi.h>
#include <memoryapi.h>
#include <minwindef.h>
#include <windows.h>
#include <tlhelp32.h>
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <winnt.h>
#include "offsets.h"

DWORD find_pid(const char *exe_name) {
    HANDLE hSnapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
    if (hSnapshot == INVALID_HANDLE_VALUE)
        return 0;
    PROCESSENTRY32 entry;
    entry.dwSize = sizeof(PROCESSENTRY32);
    BOOL ok = Process32First(hSnapshot, &entry);
    while (ok) {
        if (_stricmp(entry.szExeFile, exe_name) == 0 ) {
            DWORD pid = entry.th32ProcessID;
            CloseHandle(hSnapshot);
            return pid;
        }
        ok = Process32Next(hSnapshot, &entry);
    }
    // not found: Game not running
    CloseHandle(hSnapshot);
    return 0;
}

uintptr_t find_module_base(DWORD pid, const char *module_name) {
    HANDLE hSnapshot = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid);
    if (hSnapshot == INVALID_HANDLE_VALUE) {
        return 0;
    }
    MODULEENTRY32 entry;
    entry.dwSize = sizeof(MODULEENTRY32);
    BOOL ok = Module32First(hSnapshot, &entry);
    while (ok) {
        if (_stricmp(entry.szModule, module_name)== 0 ) {
            uintptr_t base = (uintptr_t)entry.modBaseAddr;
            CloseHandle(hSnapshot);
            return base;
        }
        ok = Module32Next(hSnapshot, &entry);
    }

    CloseHandle(hSnapshot);
    return 0;
}
struct PlayerValues {
    int health;
    int armor;

};
BOOL read_player_int(HANDLE hProc, uintptr_t player, uintptr_t offset, int *out) {
    uintptr_t addr = player + offset;
    BOOL ok = ReadProcessMemory(hProc,(LPCVOID)addr, out, sizeof(*out), NULL);
    return ok;
}

int main(void) {
    DWORD gamePID = find_pid("ac_client.exe");
    if (gamePID == 0) {
        printf("Game process could not be found.\n");
        return 1;
    }
    printf("PID: %lu\n", gamePID);
    uintptr_t base = find_module_base(gamePID, "ac_client.exe");
    if (base == 0) {
        printf("Module base address could not be found.\n");
        return 1;
    }
    printf("Base: 0x%lx\n", (unsigned long)base);

    HANDLE GameProcess = OpenProcess(PROCESS_VM_READ, FALSE, gamePID);
    if (GameProcess == NULL) {
        printf("Error getting handle. %lu\n", GetLastError());
        return 1;
    }
    printf("Handle opened.\n");
    uintptr_t player_ptr_addr = base + LOCAL_PLAYER_PTR;
    uint32_t player;
    BOOL ok = ReadProcessMemory(GameProcess, (LPCVOID)player_ptr_addr, &player, sizeof(player), NULL);

    int health;
    BOOL ok2 = ok && read_player_int(GameProcess, player, HEALTH_OFFSET, &health);
    printf("ok: %d, ok2: %d\n", ok, ok2);
    if (ok2)
        printf("Health:%d\n", health);

    CloseHandle(GameProcess);
    return 0;
}
