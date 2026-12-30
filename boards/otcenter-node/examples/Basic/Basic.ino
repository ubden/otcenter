// Üç pin: bir kapı kontağı, bir ölçüm, bir vana. ESP32 ailesinde ve ESP8266'da çalışacak
// biçimde yazıldı.
// Three pins: a door contact, a measurement and a valve.
#include <OtcNode.h>

// Ayarlar: otcenter_config.example.h dosyasını bu programın yanına otcenter_config.h adıyla
// kopyalayıp doldurun. Dosya yoksa program örnek değerlerle derlenir ama bağlanamaz.
#if __has_include("otcenter_config.h")
#include "otcenter_config.h"
#else
#include <otcenter_config.example.h>
#endif

#if defined(ESP8266)
constexpr uint8_t kDoor = 4;
constexpr uint8_t kValve = 5;
constexpr uint8_t kPressure = A0;
#elif CONFIG_IDF_TARGET_ESP32
constexpr uint8_t kDoor = 4;
constexpr uint8_t kValve = 25;
constexpr uint8_t kPressure = 34;
#else  // ESP32-S3, ESP32-C3 ve ötekiler. Kartınızın şemasına bakın.
constexpr uint8_t kDoor = 4;
constexpr uint8_t kValve = 10;
constexpr uint8_t kPressure = 3;
#endif

OtcNode node;

void setup() {
  Serial.begin(115200);
  pinMode(kDoor, INPUT_PULLUP);
  pinMode(kValve, OUTPUT);

  // OTCenter'ın göreceği adlar.
  node.input(kDoor, "Kapı");
  node.analog(kPressure, "Basınç");
  node.output(kValve, "Vana");
  node.write(kValve, false);
  node.safeState([] { node.write(kValve, false); });

  // Ağ beklenmez; node.loop() ağ gelince bağlanır, gidince yeniden bağlanır.
  node.joinWifi(OTC_WIFI_NAME, OTC_WIFI_PASSWORD);
  configTime(0, 0, OTC_TIME_SERVER);
  if (!node.begin(otcenterConfig())) Serial.println(node.problem());
}

void loop() {
  node.loop();

  // Vana yalnız kapı kapalıyken açılır. Bu kural ağ olmadan da çalışır.
  const bool open = digitalRead(kDoor) == LOW;
  static bool wasOpen = false;
  if (open != wasOpen) node.write(kValve, open);
  wasOpen = open;
}
