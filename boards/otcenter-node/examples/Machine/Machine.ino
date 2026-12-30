// Küçük bir makine: başlat düğmesi depoyu doldurur, seviye şalteri durdurur. Makinenin mantığı
// ağı hiç beklemez; ağ gidince yalnız izleme durur. ESP32 ailesi içindir.
// A small machine whose logic never waits for the network.
//
// Acil durdurma bu programda yoktur ve olmamalıdır: pompanın beslemesini doğrudan kesen bir
// donanımla yapılır.
#include <OtcNode.h>

// Ayarlar: otcenter_config.example.h dosyasını bu programın yanına otcenter_config.h adıyla
// kopyalayıp doldurun. Dosya yoksa program örnek değerlerle derlenir ama bağlanamaz.
#if __has_include("otcenter_config.h")
#include "otcenter_config.h"
#else
#include <otcenter_config.example.h>
#endif

#if CONFIG_IDF_TARGET_ESP32
constexpr uint8_t kStart = 4;
constexpr uint8_t kStop = 16;
constexpr uint8_t kFull = 17;
constexpr uint8_t kPump = 25;
constexpr uint8_t kFaultLamp = 26;
constexpr uint8_t kNetworkLamp = 27;
constexpr uint8_t kTemperature = 34;
#else  // ESP32-S3, ESP32-C3 ve ötekiler. Kartınızın şemasına bakın.
constexpr uint8_t kStart = 4;
constexpr uint8_t kStop = 5;
constexpr uint8_t kFull = 6;
constexpr uint8_t kPump = 7;
constexpr uint8_t kFaultLamp = 10;
constexpr uint8_t kNetworkLamp = 1;
constexpr uint8_t kTemperature = 3;
#endif

// Bu sürede dolmazsa bir şey bozuktur: hortum çıkmış veya şalter takılmıştır.
constexpr uint32_t kLongestFill = 20000;

enum class Step : uint8_t { Waiting, Filling, Fault };

OtcNode node;
Step step = Step::Waiting;
uint32_t startedAt = 0;
uint32_t fillings = 0;

// Düğmeler ve şalter toprağa çeker. "Durdur" ve "Dolu" kapalı kontaktır: tel koparsa makine durur.
bool isPressed(uint8_t pin) { return digitalRead(pin) == LOW; }
bool isBroken(uint8_t pin) { return digitalRead(pin) == HIGH; }

void go(Step next) {
  step = next;
  node.write(kPump, next == Step::Filling);
  node.write(kFaultLamp, next == Step::Fault);
}

void runMachine() {
  const uint32_t now = millis();
  static bool wasPressed = true;  // Açılışta basılı duran düğme makineyi başlatmaz.
  const bool pressed = isPressed(kStart);
  const bool isStart = pressed && !wasPressed;
  wasPressed = pressed;

  const bool mustStop = isBroken(kStop);
  const bool isFull = isBroken(kFull);
  switch (step) {
    case Step::Waiting:
      if (isStart && !mustStop && !isFull) {
        startedAt = now;
        go(Step::Filling);
      }
      break;
    case Step::Filling:
      if (mustStop) {
        go(Step::Waiting);
      } else if (isFull) {
        ++fillings;
        node.tell("fillings", fillings);
        go(Step::Waiting);
      } else if (now - startedAt >= kLongestFill) {
        go(Step::Fault);
      }
      break;
    case Step::Fault:
      // Arızayı bir insan siler: önce durdur düğmesi.
      if (mustStop) go(Step::Waiting);
      break;
  }
}

void setup() {
  Serial.begin(115200);
  for (uint8_t pin : {kStart, kStop, kFull}) pinMode(pin, INPUT_PULLUP);
  for (uint8_t pin : {kPump, kFaultLamp, kNetworkLamp}) pinMode(pin, OUTPUT);

  node.input(kStart, "Başlat");
  node.input(kStop, "Durdur");
  node.input(kFull, "Depo dolu");
  node.output(kPump, "Pompa");
  node.output(kFaultLamp, "Arıza lambası");
  node.output(kNetworkLamp, "Ağ lambası");
  node.analog(kTemperature, "Sıcaklık");
  // Pini olmayan bir değer. Birimi verildiği için sayı olarak görünür.
  node.external("fillings", otc::Direction::In, "Dolum sayısı", "adet");
  node.tell("fillings", 0);
  go(Step::Waiting);
  node.write(kNetworkLamp, false);

  // OTCenter kartı yeniden başlatmadan önce: pompa durur. Bundan sonra loop() çağrılmaz.
  // Elektrik kesilince veya program çökünce bu çağrılmaz. Pompanın rölesi, pin boşta kalınca
  // bırakacak biçimde bağlanmalıdır.
  node.safeState([] { go(Step::Waiting); });
  // Ağın gelip gitmesi makineyi etkilemez, yalnız lambayı.
  node.onConnection([](bool isOnline) { node.write(kNetworkLamp, isOnline); });

  node.joinWifi(OTC_WIFI_NAME, OTC_WIFI_PASSWORD);
  configTime(0, 0, OTC_TIME_SERVER);
  if (!node.begin(otcenterConfig())) Serial.println(node.problem());
}

void loop() {
  runMachine();
  // Genellikle 2 ms'den kısa. Program inerken ve bağlantı kurulurken daha uzun sürer; süreler
  // README'de. O kadar bekleyemeyen bir iş kesme (interrupt) veya donanım ister.
  node.loop();
}
