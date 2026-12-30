// Stand-in. Declarations as in
// https://github.com/esp8266/Arduino/blob/3.1.2/libraries/ESP8266WiFi/src/ESP8266WiFiSTA.h
// https://github.com/esp8266/Arduino/blob/3.1.2/libraries/ESP8266WiFi/src/ESP8266WiFiGeneric.h
// https://github.com/esp8266/Arduino/blob/3.1.2/cores/esp8266/IPAddress.h
#pragma once

#include <cstdint>

class IPAddress {
 public:
  explicit IPAddress(uint32_t address = 0) : address_(address) {}
  bool isSet() const { return address_ != 0; }
  uint8_t operator[](int index) const { return static_cast<uint8_t>(address_ >> (8 * index)); }

 private:
  uint32_t address_;
};

typedef enum WiFiMode { WIFI_OFF = 0, WIFI_STA = 1, WIFI_AP = 2, WIFI_AP_STA = 3 } WiFiMode_t;
typedef enum { WL_IDLE_STATUS = 0, WL_CONNECTED = 3, WL_DISCONNECTED = 7 } wl_status_t;

class ESP8266WiFiClass {
 public:
  void persistent(bool persistent);
  bool mode(WiFiMode_t mode);
  bool setAutoReconnect(bool autoReconnect);
  wl_status_t begin(const char* ssid, const char* passphrase = nullptr, int32_t channel = 0,
                    const uint8_t* bssid = nullptr, bool connect = true);
  bool reconnect();
  bool isConnected();
  IPAddress localIP();
  int8_t RSSI();
};
extern ESP8266WiFiClass WiFi;
