// Bir dolum istasyonu: kapı kontağı, basınç ölçümü ve vana.
// A filling station: a door contact, a pressure sensor and a valve.
#include <OtcNode.h>
#include <WiFi.h>

constexpr uint8_t kDoor = 4;
constexpr uint8_t kPressure = 34;
constexpr uint8_t kValve = 25;

OtcNode node;

void setup() {
  Serial.begin(115200);
  pinMode(kDoor, INPUT_PULLUP);
  pinMode(kValve, OUTPUT);

  node.input(kDoor, "Kapı");
  node.analog(kPressure, "Basınç");
  node.output(kValve, "Vana");
  node.write(kValve, false);
  // OTCenter kartı yeniden başlatmadan önce çağrılır: makine için güvenli durum.
  node.safeState([] { node.write(kValve, false); });

  // Bağlanmasını beklemeyin; node.loop() ağ gelince kendisi bağlanır.
  WiFi.begin("agin-adi", "agin-parolasi");
  // Saat bilinmeden hiçbir program yüklenmez.
  configTime(0, 0, "10.0.1.5");

  otc::Config config;
  config.name = "dolum-1";
  config.password = "bu-kartin-parolasi";
  config.broker = "10.0.1.5";
  // MQTT sunucusunun sertifikası; otcenter_config.example.h nereden alınacağını anlatır.
  // Boş kalırsa bağlantı şifresizdir ve ağdaki herkes parolayı okur.
  // config.brokerCertificate = "64 hane";
  // Bu ikisini OTCenter gösterir: cihazın sayfası, "Program geçmişi", "Kartın tanıması
  // gerekenler". Boş kalırsa kart ağdan program almaz.
  // config.loadKey = "130 hane";
  // config.loadCertificate = "64 hane";
  config.port = 1883;
  if (!node.begin(config)) Serial.println(node.problem());
}

void loop() {
  node.loop();

  // Vana yalnız kapı kapalıyken açılır. Bu kural ağ olmadan da çalışır.
  const bool isDoorClosed = digitalRead(kDoor) == LOW;
  static bool wasOpen = false;
  const bool open = isDoorClosed && analogReadMilliVolts(kPressure) < 1500;
  if (open != wasOpen) node.write(kValve, open);
  wasOpen = open;
}
