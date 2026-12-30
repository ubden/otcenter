// Stand-in. Values of the ready-made libraries of the core:
// https://github.com/espressif/esp32-arduino-lib-builder/blob/release/v5.5/configs/defconfig.common
#pragma once

#if defined(FAKE_ESP32S3)
#define CONFIG_IDF_TARGET "esp32s3"
#define CONFIG_IDF_TARGET_ESP32S3 1
#else
#define CONFIG_IDF_TARGET "esp32"
#define CONFIG_IDF_TARGET_ESP32 1
#endif
#define CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE 1
#define CONFIG_ESP_COREDUMP_ENABLE_TO_FLASH 1
#define CONFIG_ESP_TASK_WDT_CHECK_IDLE_TASK_CPU0 1
