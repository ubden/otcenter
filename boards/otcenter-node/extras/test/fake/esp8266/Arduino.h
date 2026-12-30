// Stand-in. Declarations as in
// https://github.com/esp8266/Arduino/blob/3.1.2/cores/esp8266/Arduino.h
// https://github.com/esp8266/Arduino/blob/3.1.2/cores/esp8266/Esp.h
// https://github.com/esp8266/Arduino/blob/3.1.2/variants/generic/common.h
#pragma once

#include "../common/arduino_macros.h"
#include "user_interface.h"

#define INPUT 0x00
#define INPUT_PULLUP 0x02
#define OUTPUT 0x01
#define PIN_A0 (17)
static const uint8_t A0 = PIN_A0;

// From umm_malloc/umm_malloc_cfg.h, on by default.
#define UMM_INFO

int analogRead(uint8_t pin);
void configTime(int timezone, int daylightOffset_sec, const char* server1, const char* server2 = nullptr,
                const char* server3 = nullptr);

class EspClass {
 public:
  static void wdtFeed();
  static void restart();
  static uint32_t getFreeHeap();
  static uint32_t getMaxFreeBlockSize();
  static uint32_t getFreeSketchSpace();
  static struct rst_info* getResetInfoPtr();
  static bool flashRead(uint32_t address, uint8_t* data, size_t size);
  static bool flashRead(uint32_t address, uint32_t* data, size_t size);
  static uint8_t* random(uint8_t* resultArray, const size_t outputSizeBytes);
  static uint32_t random();
};
extern EspClass ESP;
