// Stand-in for https://github.com/espressif/esp-idf/blob/v5.5/components/esp_adc/include/esp_adc/adc_oneshot.h
#pragma once

#include "../esp_err.h"

typedef enum { ADC_UNIT_1, ADC_UNIT_2 } adc_unit_t;
typedef enum { ADC_CHANNEL_0, ADC_CHANNEL_1, ADC_CHANNEL_6 = 6 } adc_channel_t;

extern "C" esp_err_t adc_oneshot_io_to_channel(int io_num, adc_unit_t* const unit_id,
                                               adc_channel_t* const channel);
