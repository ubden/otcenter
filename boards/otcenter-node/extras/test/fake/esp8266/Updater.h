// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/cores/esp8266/Updater.h
#pragma once

#include <cstddef>
#include <cstdint>

#define U_FLASH 0

class UpdaterClass {
 public:
  bool begin(size_t size, int command = U_FLASH, int ledPin = -1, uint8_t ledOn = 0);
  size_t write(uint8_t* data, size_t len);
  bool end(bool evenIfRemaining = false);
  bool hasError();
};
extern UpdaterClass Update;
