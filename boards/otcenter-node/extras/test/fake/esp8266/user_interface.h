// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/tools/sdk/include/user_interface.h
#pragma once

#include <cstdint>

enum rst_reason {
  REASON_DEFAULT_RST = 0,
  REASON_WDT_RST = 1,
  REASON_EXCEPTION_RST = 2,
  REASON_SOFT_WDT_RST = 3,
  REASON_SOFT_RESTART = 4,
  REASON_DEEP_SLEEP_AWAKE = 5,
  REASON_EXT_SYS_RST = 6
};
struct rst_info {
  uint32_t reason;
  uint32_t exccause;
};
#define STATION_IF 0x00

extern "C" bool wifi_get_macaddr(uint8_t if_index, uint8_t* macaddr);
