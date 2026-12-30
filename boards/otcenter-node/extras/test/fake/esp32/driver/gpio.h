// Stand-in for https://github.com/espressif/esp-idf/blob/v5.5/components/esp_driver_gpio/include/driver/gpio.h
// and https://github.com/espressif/esp-idf/blob/v5.5/components/hal/include/hal/gpio_types.h
#pragma once

#include "../esp_err.h"

typedef enum { GPIO_NUM_NC = -1, GPIO_NUM_0 = 0, GPIO_NUM_MAX = 40 } gpio_num_t;
typedef struct {
  uint32_t fun_sel;
  uint32_t sig_out;
  int drv;
  bool pu;
  bool pd;
  bool ie;
  bool oe;
  bool oe_ctrl_by_periph;
  bool oe_inv;
  bool od;
  bool slp_sel;
} gpio_io_config_t;

#define SOC_GPIO_VALID_GPIO_MASK 0xFF0EFFFFFFULL
#define GPIO_IS_VALID_GPIO(gpio_num) \
  ((gpio_num >= 0) && (((1ULL << (gpio_num)) & SOC_GPIO_VALID_GPIO_MASK) != 0))

extern "C" {
esp_err_t gpio_get_io_config(gpio_num_t gpio_num, gpio_io_config_t* out_io_config);
int gpio_get_level(gpio_num_t gpio_num);
}
