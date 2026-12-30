// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/cores/esp8266/flash_hal.h
// The area for files of this chip can be changed by the tests.
#pragma once

#include <cstdint>

extern uint32_t fakeFilesSize;
#define FS_PHYS_ADDR ((uint32_t)0x200000)
#define FS_PHYS_SIZE (fakeFilesSize)
