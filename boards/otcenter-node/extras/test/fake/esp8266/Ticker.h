// Stand-in for https://github.com/esp8266/Arduino/blob/3.1.2/libraries/Ticker/src/Ticker.h
#pragma once

#include <cstdint>
#include <functional>

class Ticker {
 public:
  using callback_function_t = std::function<void(void)>;
  void attach(float seconds, callback_function_t callback);
  void detach();
};
