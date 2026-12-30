// Stand-in for https://github.com/espressif/esp-idf/blob/v5.5/components/esp_app_format/include/esp_app_desc.h
#pragma once

#include <cstdint>

typedef struct {
  uint32_t magic_word;
  uint32_t secure_version;
  uint32_t reserv1[2];
  char version[32];
  char project_name[32];
  char time[16];
  char date[16];
  char idf_ver[32];
  uint8_t app_elf_sha256[32];
  uint32_t reserved[20];
} esp_app_desc_t;
static_assert(sizeof(esp_app_desc_t) == 256);

extern "C" const esp_app_desc_t* esp_app_get_description(void);
