// Kartın ayarları. OTCenter bu dosyayı bir cihaz için hazırladı: Dolum _kartı_ _ __/ _/_#error
// Settings of a board, made by OTCenter for one device: Dolum _kartı_ _ __/ _/_#error
//
// Dosyayı otcenter_config.h adıyla programınızın (.ino) klasörüne koyun ve DOLDURUN yazan
// yerleri doldurun. OTCenter bu dosyaya hiçbir parola yazmaz.
// Put this file into the folder of your sketch (.ino) as otcenter_config.h and fill in the
// places marked FILL IN. OTCenter writes no password into this file.
//
// Doldurunca parolalar burada açık yazıyla durur: dosyayı herkese açık bir depoya (git)
// koymayın, kimseye göndermeyin. Derlenen program dosyası da onları içerir.
// Once filled in, the passwords stand here in the open: do not put this file into a public
// repository and do not send it to anybody. The compiled program holds them too.
#pragma once

#include <OtcNode.h>

// --- 1. Kartın adı / Name of the board ---
// OTCenter'daki "Kartın adı" ile aynı kalmalı.
// Has to stay the same as the name of the board in OTCenter.
#define OTC_NAME "dolum-1"

// --- 2. Wi-Fi ---
// DOLDURUN: ağın adını ve parolasını ağın yöneticisi verir. Kartların çoğu yalnız 2,4 GHz
// ağları görür.
// FILL IN: whoever runs the network knows its name and password. Most boards see only
// networks at 2.4 GHz.
#define OTC_WIFI_NAME ""
#define OTC_WIFI_PASSWORD ""

// --- 3. MQTT sunucusu / MQTT broker ---
// OTCenter bu cihaza bu MQTT sunucusu üzerinden ulaşıyor.
// OTCenter reaches this device through this broker.
#define OTC_BROKER "192.0.2.5"
#define OTC_BROKER_PORT 8883

// DOLDURUN: kartın kendi MQTT parolası, en çok 64 karakter. Hesabı MQTT sunucusunun
// yöneticisi açar; kullanıcı adı yukarıdaki OTC_NAME değeridir. OTCenter'ın kendi MQTT
// parolasını buraya yazmayın.
// FILL IN: the board's own MQTT password, up to 64 characters. Whoever runs the broker makes
// the account; its user name is OTC_NAME above. Do not use the MQTT password of OTCenter.
#define OTC_PASSWORD ""

// MQTT sunucusunun sertifikası (SHA-256), bu cihaz için OTCenter'da onaylandığı gibi.
// Sertifika yenilenmeden önce karta yeni değeri içeren programı yükleyin.
// Certificate of the broker (SHA-256), as accepted in OTCenter for this device. Before
// it is renewed, load a program with the new value into the board.
#define OTC_BROKER_CERTIFICATE "5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c5c"

// --- 4. Ağdan program yükleme / Loading programs over the network ---
// OTCenter'ın açık anahtarı ve sertifikası (SHA-256). Kart yalnız bu OTCenter'dan program
// alır. İkisi de gizli değildir.
// The public key and the certificate (SHA-256) of OTCenter. The board takes programs
// only from this OTCenter. Neither is a secret.
#define OTC_LOAD_KEY "04a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1"
#define OTC_LOAD_CERTIFICATE "b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2"

// Kartın saati buradan gelir. Saat bilinmeden kart ağdan hiçbir program almaz.
// The board gets the time from here. Without it the board takes no program over the network.
// Bu sunucu internettedir. Kart internete çıkamıyorsa fabrikadaki bir saat sunucusunun
// (NTP) adresini yazın.
// This server is on the internet. If the board cannot get there, enter the address of a
// time server (NTP) in the plant.
#define OTC_TIME_SERVER "pool.ntp.org"

// -----------------------------------------------------------------------------------------------
// Buradan aşağısını değiştirmeyin.

inline otc::Config otcenterConfig() {
  // Yalnız biri doluysa node.begin() bunu söyler.
  const auto orNothing = [](const char* text) { return text[0] ? text : nullptr; };
  otc::Config config;
  config.name = OTC_NAME;
  config.password = OTC_PASSWORD;
  config.broker = OTC_BROKER;
  config.port = OTC_BROKER_PORT;
  config.brokerCertificate = OTC_BROKER_CERTIFICATE;
  config.loadKey = orNothing(OTC_LOAD_KEY);
  config.loadCertificate = orNothing(OTC_LOAD_CERTIFICATE);
  return config;
}
