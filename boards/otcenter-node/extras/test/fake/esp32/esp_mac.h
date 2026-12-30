// Stand-in for https://github.com/espressif/esp-idf/blob/v5.5/components/esp_hw_support/include/esp_mac.h
#pragma once

#include "esp_err.h"

typedef enum { ESP_MAC_WIFI_STA, ESP_MAC_WIFI_SOFTAP } esp_mac_type_t;

extern "C" esp_err_t esp_read_mac(uint8_t* mac, esp_mac_type_t type);
