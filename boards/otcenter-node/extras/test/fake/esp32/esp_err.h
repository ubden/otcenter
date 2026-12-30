// Stand-in for https://github.com/espressif/esp-idf/blob/v5.5/components/esp_common/include/esp_err.h
#pragma once

#include <cstddef>
#include <cstdint>

typedef int esp_err_t;
#define ESP_OK 0
#define ESP_FAIL -1
#define ESP_ERR_INVALID_STATE 0x103
#define ESP_ERR_NOT_FOUND 0x105
