// Kartın ayarları. OTCenter bu dosyayı büyük ölçüde doldurulmuş olarak verir: cihazın sayfası,
// "Program geçmişi" sekmesi, "Kartın tanıması gerekenler", "Ayar dosyasını indir". Elle yapmak
// için bu dosyayı programınızın (.ino) yanına otcenter_config.h adıyla kopyalayın ve kopyayı
// doldurun. Bu dosyanın kendisini değiştirmeyin.
//
// Settings of the board. OTCenter offers this file with most values filled in: page of the
// device, "Program history", "What the board has to know", "Download settings file". To do it by
// hand, copy this file next to your sketch as otcenter_config.h and fill in the copy.
//
// Kopyada parolalar açık yazıyla durur: git'e eklemeyin, kimseye göndermeyin. Derlenen program
// dosyası da onları içerir; o dosyayı alan herkes okuyabilir.
#pragma once

#include <OtcNode.h>

// --- 1. Kartın adı -----------------------------------------------------------------------------
// Adı siz seçersiniz: 1-32 karakter, küçük harf, rakam ve '-'. Her kartta başka olmalı.
// OTCenter'da cihazı eklerken bağlantı olarak "ESP + OTCenter (MQTT)" seçilir ve aynı ad
// "Kartın adı" kutusuna yazılır.
#define OTC_NAME "dolum-1"

// --- 2. Wi-Fi ----------------------------------------------------------------------------------
// Ağın yöneticisinden alınır. ESP32, ESP32-S3, ESP32-C3 ve ESP8266 yalnız 2,4 GHz ağları görür.
#define OTC_WIFI_NAME "ag-adi"
#define OTC_WIFI_PASSWORD "ag-parolasi"

// --- 3. MQTT sunucusu --------------------------------------------------------------------------
// OTCenter'daki cihazın adresi ve portu ile aynı sunucu. Adres veya ad yazılabilir;
// ".local" ile biten adlar çalışmaz.
#define OTC_BROKER "10.0.1.5"
#define OTC_BROKER_PORT 8883

// Kart sunucuya kendi adıyla (OTC_NAME) ve bu parolayla girer. OTCenter bu hesabı AÇMAZ ve
// göstermez: hesabı MQTT sunucusunda siz açarsınız. Her karta ayrı hesap verin ve hesabı yalnız
// otc/v1/<ad>/ altındaki konularla sınırlayın. En çok 64 karakter.
#define OTC_PASSWORD ""

// MQTT sunucusunun sertifikasının SHA-256 değeri, 64 hane, iki nokta olmadan. OTCenter'da cihazın
// bağlantısında "Sertifika parmak izi" doluysa aynı değerdir; yoksa sunucunun sertifika
// dosyasından alınır:
//   openssl x509 -in server.crt -outform der | openssl dgst -sha256
// Sertifika yenilenince kart bağlanamaz: önce yeni değeri içeren programı yükleyin.
// Şifresiz bağlantı için nullptr yazın (portu da 1883 yapın). O zaman ağdaki herkes parolayı
// okuyabilir.
#define OTC_BROKER_CERTIFICATE ""

// --- 4. Ağdan program yükleme ------------------------------------------------------------------
// İkisi de boş kalırsa kart çalışır ve izlenir, ama ağdan hiçbir program almaz.
// Yeri: OTCenter'da bu cihazın sayfası, "Program geçmişi" sekmesi, "Kartın tanıması gerekenler",
// "Değerleri tek tek göster". Bölümü mühendis yetkisi olan görür; cihaz önce eklenmiş olmalıdır.
// Değerlerin yanındaki düğme kopyalar.

// "Açık anahtar (ECDSA P-256)", 130 hane.
#define OTC_LOAD_KEY ""
// "Sertifika (SHA-256)", 64 hane. "Ağ erişimi açılınca belli olur." yazıyorsa önce
// Ayarlar, "Ağ erişimi" bölümünden erişimi açın. Orada "Sertifika parmak izi (SHA-256)" olarak
// da görünür. Bu, MQTT sunucusunun değil OTCenter'ın sertifikasıdır.
#define OTC_LOAD_CERTIFICATE ""

// Kartın saati buradan gelir. Saat bilinmeden kart hiçbir yüklemeyi kabul etmez. OTCenter saat
// sunucusu değildir; fabrikadaki NTP sunucusunun adresi yazılır. Kart internete çıkabiliyorsa
// "pool.ntp.org" da olur.
#define OTC_TIME_SERVER "10.0.1.1"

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
