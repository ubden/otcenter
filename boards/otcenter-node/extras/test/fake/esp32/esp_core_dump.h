// Stand-in for https://github.com/espressif/esp-idf/blob/v5.5/components/espcoredump/include/esp_core_dump.h
#pragma once

#include "esp_err.h"

extern "C" esp_err_t esp_core_dump_image_check(void);
