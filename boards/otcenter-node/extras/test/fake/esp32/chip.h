// The controls of the ESP32 in memory, for the tests of src/esp32.
#pragma once

#include <map>
#include <string>
#include <vector>

#include "../server.h"
#include "driver/gpio.h"
#include "esp_ota_ops.h"
#include "esp_system.h"
#include "esp_task_wdt.h"
#include "esp_timer.h"

struct FakeEsp32 {
  uint32_t tick = 1000;
  FakeServer server;
  bool hasAddress = true;
  bool isAnswerLate = false;      // The name server answers only with answerNames().
  int handshakeSteps = 0;         // Each handshake needs two.
  bool isNoisy = false;           // mbedTLS ignores what the server sends, and asks for more.

  std::map<std::string, std::string> store;  // The NVS.
  int storeError = 0;

  bool hasSecondSlot = true;
  esp_ota_img_states_t state = ESP_OTA_IMG_VALID;
  bool isImageRight = true;
  bool isErasedAtOnce = false;
  std::string slot;
  int openUpdates = 0;
  int bootSelections = 0;
  int confirmations = 0;
  int returns = 0;
  int restarts = 0;

  uint64_t timerTime = 0;         // 0: the timer does not run.
  uint32_t watchdogTime = 0;
  int watchdogMeals = 0;

  std::map<int, int> levels;
  std::map<int, bool> isInput;
  std::map<int, int> millivolts;
  std::vector<std::string> wifi;  // The calls, in order.
};

extern FakeEsp32 chip;
void answerNames();
// Only the ESP8266 needs a turn for its network.
inline void network() {}
