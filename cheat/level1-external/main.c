// Includes
#include <minwindef.h>
#include <windows.h>
#include <tlhelp32.h>
#include <stdio.h>
#include <string.h>
#include <stdint.h>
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


int main(void) {
    DWORD gamePID = find_pid("ac_client.exe");
    if (gamePID == 0) {
        printf("Game process could not be found.\n");
        return 1;
    }
    printf("PID: %lu\n", gamePID);
    return 0;
}
