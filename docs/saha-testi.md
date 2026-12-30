# Saha testi

OTCenter bugüne kadar yalnızca kendi simülatörleriyle denendi. Simülatör bizim varsayımlarımızı tekrar eder, gerçek cihazın davranışını kanıtlamaz. Bir yetenek ancak burada anlatılan deneme yapılıp kaydı `docs/saha/` altına konunca **sahada doğrulandı** sayılır.

Deneme iki bölümdür. Birinci bölüm cihaza hiçbir şey yazmaz. İkinci bölüm yazar; ayrı bir karar ve ayrı bir onay ister.

## Başlamadan önce

1. **Çalışan makineden uzak durun.** İlk denemeyi masadaki, makineye bağlı olmayan bir cihazda yapın. Başka yol yoksa bakım duruşunu bekleyin ve sorumlu kişiyle konuşun.
2. **Eldeki yedeği alın.** Cihazın programını önce üreticinin kendi yazılımıyla alıp ayrı bir yere koyun. OTCenter'ın aldığı yedek bununla karşılaştırılacak.
3. **Hesap.** Cihaz izin veriyorsa yalnızca okuma yetkisi olan bir kullanıcı açın. Parolayı kayda, e-postaya veya sohbete yazmayın; yalnızca cihaz formuna girin.
4. **Bağlantı sayısı.** Bazı cihazlar az sayıda bağlantı kabul eder ve yenisi gelince eskisini kapatır. Panel ya da SCADA aynı cihaza bağlıysa önce onu denetleyin.
5. **Trafik kaydı.** Olanak varsa Wireshark ile denemenin trafiğini kaydedin. Beklenmeyen bir yanıt gelirse nedeni oradan bulunur. Kayıtta parola veya program bulunabilir; paylaşmadan önce içine bakın.

Şunlardan biri olursa hemen durun, cihazın OTCenter bağlantısını kaldırın ve kayda yazın: CPU durum değiştirdi, hata lambası yandı, panel ya da SCADA bağlantısı koptu, çevrim süresi belirgin uzadı.

## Bölüm 1: yalnızca okuma

| Adım | OTCenter'da | Neyle karşılaştırılır |
|---|---|---|
| 1. Bağlantı | Cihaz formunda **Bağlantıyı dene** | Cihaz yanıt veriyor, CPU çalışmaya devam ediyor |
| 2. Kimlik | Cihaz sayfasındaki kimlik bilgileri | Etiketteki sipariş kodu, seri no; üretici yazılımındaki yazılım sürümü |
| 3. Çizim | Cihaz sayfasındaki çizim | Eldeki cihaz: klemens sırası, lambalar, portlar |
| 4. Sağlık | RUN ve STOP | Ön yüzdeki lamba. Durumu değiştiren kişi siz olun, OTCenter değil |
| 5. Hata | Zararsız bir hata (örneğin boş kart yuvası) | Üretici yazılımının gösterdiği hata |
| 6. Canlı giriş ve çıkış | **Giriş / çıkış** sekmesi | Bir girişe elle sinyal verin; doğru klemens yanmalı, komşusu yanmamalı |
| 7. Kesinti | Ağ kablosunu 1 dakika çıkarın | Önce "yanıt yok", takınca kendiliğinden düzelir |
| 8. Yedek | **Program geçmişi** > **Şimdi yedekle** | İkinci yedek yeni sürüm oluşturmamalı. Dosya, üretici yazılımında açılmalı |
| 9. Dışarıdan değişiklik | Üretici yazılımıyla küçük bir değişiklik yükleyin | OTCenter değişikliği fark etmeli. Eski programı geri yükleyince bu da görünmeli |
| 10. Uzun süre | 24 saat izleme | Çevrim süresi, bağlantı sayısı ve cihaz günlüğü başlangıçtakiyle aynı |

Cihazın vermediği bir adımı "yok" diye yazın. Boş bırakılan adım denenmemiş sayılır.

## Bölüm 2: programı yükleme

Bugün yalnızca ESP kartları için vardır ve yalnızca birinci bölüm sorunsuz bittiyse yapılır.

1. Kartın pinlerine motor, vana veya ısıtıcı bağlı olmasın.
2. Tam yedek alınmış ve bilgisayarda açılmış olsun. USB kablosu elinizin altında olsun; ağdan yükleme yarım kalırsa kart ancak onunla kurtulur.
3. Zararsız bir deneme programı yükleyin: yalnızca kartın kendi lambasını yakan ve OTCenter'a bağlanan bir program.
4. Yükleme sürerken bir kez kartın beslemesini kesin. ESP32 eski programla açılmalı. ESP8266 bunu yapamaz, orada bu adımı atlayın.
5. Bilerek bağlanamayan bir program yükleyin. ESP32 süre dolunca eski programa dönmeli ve OTCenter "Kart eski programına döndü" yazmalı.
6. İlk programı geri yükleyin ve özetinin aynı olduğunu görün.

## ESP kartları: kitaplığın ilk denemesi

`boards/otcenter-node` kitaplığı bugüne kadar yalnızca bilgisayarda, taklit kart başlıklarıyla denendi; hiçbir yonga için derlenmedi. İlk kez bir karta konurken aşağıdaki sıra izlenir. Kart masada durur, pinlerine motor, vana veya ısıtıcı bağlı değildir, USB kablosu takılıdır.

Önce derleme. Komutlar `boards/otcenter-node` klasöründe çalıştırılır, `<çıktı>` deponun dışında bir klasördür:

```powershell
arduino-cli compile --warnings all --fqbn esp32:esp32:esp32:PartitionScheme=min_spiffs --library . --output-dir <çıktı>/esp32 examples/Machine
arduino-cli compile --warnings all --fqbn esp32:esp32:esp32s3:PartitionScheme=min_spiffs,CDCOnBoot=cdc --library . --output-dir <çıktı>/s3 examples/Machine
arduino-cli compile --warnings all --fqbn esp32:esp32:esp32c3:PartitionScheme=min_spiffs,CDCOnBoot=cdc --library . --output-dir <çıktı>/c3 examples/Machine
arduino-cli compile --warnings all --fqbn esp8266:esp8266:generic:eesz=4M1M,mmu=4816H --library . --output-dir <çıktı>/8266 examples/Esp8266
```

ESP32 `.map` dosyasında `verifyRollbackLater` işlevinin kitaplıktan geldiğine bakın. Arduino çekirdeğinden geliyorsa kart eski programa dönemez; ağdan yükleme denenmez.

| Adım | Ne yapılır | Ne görülmeli |
|---|---|---|
| 1. Bağlantı | Kabloyla yükleyin, şifresiz MQTT ile bağlayın | Durum, sağlık ve pinler OTCenter'da. Bir girişe elle sinyal verince doğru pin değişir |
| 2. Şifreli bağlantı | Parmak izini önce doğru, sonra bir hanesi yanlış girin | Yalnızca doğru olan bağlanır. Bağlanma süresini, en uzun `node.loop()` süresini ve kalan yığını kayda yazın |
| 3. Kopan ağ | Erişim noktasını bir gün boyunca dakikada bir kapatıp açın; sonra yanıt vermeyen bir MQTT sunucusu deneyin | Boş bellek sürekli azalmaz, kartın asıl işi durmaz |
| 4. Yükleme | ESP32: ağdan yükleyin | OTCenter'daki özet dosyanınkiyle aynı, kart onaylı |
| 5. Bağlanamayan program | ESP32: ağ bilgisi yanlış bir program yükleyin | 180 saniye sonra eski program döner |
| 6. Takılan program | ESP32: önce `setup()` içinde, sonra `node.loop()` çağrılmadan bekleyen bir program | İlki en geç 190 saniyede eskisine döner, ikincisini bekçi 30 saniyede yeniden başlatır |
| 7. Elektrik kesintisi | ESP32: beslemeyi indirme sırasında, yeniden başlat komutundan hemen sonra ve onay beklerken kesin | Her seferinde eski program çalışır, eski iş ikinci kez kabul edilmez |
| 8. Sahte komutlar | Kartın konularına on dakika boyunca geçersiz imzalı komut gönderin; kaydedilmiş gerçek komutları yeniden gönderin | Hiçbiri kabul edilmez, kartın asıl işi sürer |
| 9. ESP8266 belleği | `node.begin()` sonrasında boş belleği ve en büyük parçayı TLS ile ve TLS olmadan ölçün | İndirme sırasında bellek yeter |
| 10. ESP8266 yükleme | Kabloyla yükledikten sonra bir kez elle yeniden başlatın, sonra ağdan yükleyin | Kartın bildirdiği özet dosyanınkiyle aynı |
| 11. ESP8266 kesintisi | En sona bırakın, sonunda kablo gerekir: beslemeyi önce kopyalama başlamadan, sonra kopyalama sırasında kesin | İlkinde eski program çalışır. İkincisinde kart ancak kabloyla kurtulur; bu beklenen sonuçtur |

## Kayıt

Her cihaz için `docs/saha/<yıl-ay-gün>-<model>.md` adıyla bir dosya açın. Müşteri adı, makine adı, ağ adresi ve parola yazmayın.

```markdown
# <Marka> <model>

- Tarih, deneyen:
- Sipariş kodu, donanım sürümü, yazılım sürümü:
- OTCenter sürümü (`otcenter --version`):
- Bağlantı yöntemi ve ayarları (adres ve parola olmadan):
- Aynı anda bağlı olanlar (panel, SCADA, üretici yazılımı):

| Adım | Sonuç (doğru / yanlış / yok / denenmedi) | Görülen değer, fark |
|---|---|---|
| 1. Bağlantı | | |
| 2. Kimlik | | |
| 3. Çizim | | |
| 4. Sağlık | | |
| 5. Hata | | |
| 6. Canlı giriş ve çıkış | | |
| 7. Kesinti | | |
| 8. Yedek | | |
| 9. Dışarıdan değişiklik | | |
| 10. Uzun süre | | |

- Beklenmeyen davranış:
- Protokol notunda düzeltilecek yer:
```

## Etiketi değiştirme

- Kayıt yalnızca denenen model, yazılım sürümü ve adım için geçerlidir. Aynı ailedeki başka bir modele taşınmaz.
- Yanlış çıkan her adım önce bir simülatör testine çevrilir, sonra düzeltilir. Böylece aynı hata geri gelmez.
- Etiketi yükselten değişiklik, kaydın dosya adını yanında taşır.
