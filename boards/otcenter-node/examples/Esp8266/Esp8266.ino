// ESP8266 röle kartı: iki röle, bir düğme, bir lamba.
// A relay board with an ESP8266.
//
// Bellek azdır. README'deki "ESP8266" bölümünü okumadan ağdan yüklemeye güvenmeyin. Bu yongada
// eski programa dönüş yoktur: bozuk bir program ancak kabloyla düzeltilir.
#include <OtcNode.h>

// Ayarlar: otcenter_config.example.h dosyasını bu programın yanına otcenter_config.h adıyla
// kopyalayıp doldurun. Dosya yoksa program örnek değerlerle derlenir ama bağlanamaz.
#if __has_include("otcenter_config.h")
#include "otcenter_config.h"
#else
#include <otcenter_config.example.h>
#endif

// GPIO0, 2 ve 15 açılışta yonganın nasıl başlayacağını belirler, 6-11 belleğe bağlıdır: röle
// bağlamayın.
constexpr uint8_t kRelay1 = 5;
constexpr uint8_t kRelay2 = 4;
constexpr uint8_t kButton = 14;
constexpr uint8_t kLamp = 13;
// Birçok röle kartı LOW ile çeker. O kartlarda true yapın.
constexpr bool kIsInverted = false;

OtcNode node;

void setRelay(uint8_t pin, bool on) { node.write(pin, on != kIsInverted); }

void allOff() {
  setRelay(kRelay1, false);
  setRelay(kRelay2, false);
}

void setup() {
  Serial.begin(115200);
  node.output(kRelay1, "Fan");
  node.output(kRelay2, "Isıtıcı");
  node.output(kLamp, "Ağ lambası");
  node.input(kButton, "Düğme");
  // Önce değer, sonra yön: röle açılışta bir an bile çekmesin.
  allOff();
  for (uint8_t pin : {kRelay1, kRelay2, kLamp}) pinMode(pin, OUTPUT);
  pinMode(kButton, INPUT_PULLUP);

  node.safeState(allOff);
  node.onConnection([](bool isOnline) { node.write(kLamp, isOnline); });
  node.joinWifi(OTC_WIFI_NAME, OTC_WIFI_PASSWORD);
  configTime(0, 0, OTC_TIME_SERVER);
  if (!node.begin(otcenterConfig())) Serial.println(node.problem());
}

void loop() {
  node.loop();

  // Düğme fanı açar ve kapatır; ısıtıcı yalnız fan dönerken çalışır, fandan sonra açılır.
  static bool wasPressed = true;
  static bool isFanOn = false;
  static bool isHeaterOn = false;
  static uint32_t changedAt = 0;
  const uint32_t now = millis();
  const bool pressed = digitalRead(kButton) == LOW;
  // 50 ms: düğmenin titremesi iki basış sayılmasın.
  if (pressed != wasPressed && now - changedAt >= 50) {
    wasPressed = pressed;
    changedAt = now;
    if (pressed) {
      isFanOn = !isFanOn;
      isHeaterOn = false;
      setRelay(kRelay2, false);
      setRelay(kRelay1, isFanOn);
    }
  }
  if (isFanOn && !isHeaterOn && now - changedAt >= 3000) {
    isHeaterOn = true;
    setRelay(kRelay2, true);
  }
}
