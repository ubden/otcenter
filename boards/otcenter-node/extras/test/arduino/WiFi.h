#pragma once

struct FakeWiFi {
  void begin(const char*, const char*) {}
};
inline FakeWiFi WiFi;
