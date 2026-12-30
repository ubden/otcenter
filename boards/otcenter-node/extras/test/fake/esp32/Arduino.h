// Stand-in. Declarations as in
// https://github.com/espressif/arduino-esp32/blob/3.3.13/cores/esp32/Arduino.h
// https://github.com/espressif/arduino-esp32/blob/3.3.13/cores/esp32/esp32-hal-gpio.h
// https://github.com/espressif/arduino-esp32/blob/3.3.13/cores/esp32/esp32-hal-adc.h
#pragma once

#include "../common/arduino_macros.h"
#include "sdkconfig.h"

#define INPUT 0x01
#define OUTPUT 0x03
#define PULLUP 0x04
#define INPUT_PULLUP 0x05
#define PULLDOWN 0x08
#define INPUT_PULLDOWN 0x09

uint32_t analogReadMilliVolts(uint8_t pin);
extern "C" void configTime(long gmtOffset_sec, int daylightOffset_sec, const char* server1,
                           const char* server2 = nullptr, const char* server3 = nullptr);
// The core calls this before setup().
extern "C" bool verifyRollbackLater();
