// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/libraries/LittleFS/src/LittleFS.h
#pragma once

#include "FS.h"

class LittleFSConfig : public FSConfig {
 public:
  static constexpr uint32_t FSId = 0x4c495454;
  LittleFSConfig(bool autoFormat = true) : FSConfig(FSId, autoFormat) {}
};
extern FS LittleFS;
