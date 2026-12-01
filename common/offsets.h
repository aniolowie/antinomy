/*
 * All offsets for 1.3.0.2 of AssaultCube
 */

#ifndef OFFSETS_H
#define OFFSETS_H
//Module Base
#define LOCAL_PLAYER_PTR 0x17E0A8
//Player Base
#define EYEPOS_OFFSET 0x004
#define FEETPOS_OFFSET 0x028
#define YAW_OFFSET 0x034
#define PITCH_OFFSET 0x038
#define HEALTH_OFFSET 0xEC
#define ARMOR_OFFSET 0x0F0
#define RESERVE_WPNAMMO_OFFSET 0x104 // pistol: (0x108 − 0x104) / 4 = 1 rifle: (0x11C − 0x104) / 4 = 6
#define WPNAMMO_OFFSET 0x128

#endif
