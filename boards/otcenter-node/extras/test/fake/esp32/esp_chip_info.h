// Stand-in for https://github.com/espressif/esp-idf/blob/v5.5/components/esp_hw_support/include/esp_chip_info.h
#pragma once

#include <cstdint>

typedef struct {
  int model;
  uint32_t features;
  uint16_t revision;  // Major * 100 + minor.
  uint8_t cores;
} esp_chip_info_t;

extern "C" void esp_chip_info(esp_chip_info_t* out_info);
