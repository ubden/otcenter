# Microsoft Store sayfası, Türkçe

**Store listings > Turkish (Türkiye)** altındaki alanlara yazılacaklar, Partner Center'daki sırayla. Yalnızca üç işaretli satırların arasını kopyalayın. Bir şey değiştirince `node installer/store/check.mjs --write` komutunu çalıştırın: yeniden sayar, uzun olanı söyler.

Ürünün adı **OTCenter**. Görseller `gorsel` klasöründe: 1:1 için `logo-1x1.png`, 2:3 için `poster-2x3-tr.png`. Ekran görüntüleri en altta anlatılıyor.

## Description · Açıklama

Sınır: 10000 karakter. Şimdi: 2853.

```text
OTCenter, fabrikadaki PLC'leri, operatör panellerini, endüstriyel bilgisayarları ve IoT kartlarını tek yerde gösterir, durumlarını izler ve programlarının sürümlerini saklar. Kendi bilgisayarınızda, birlikte kurulan bir Windows hizmeti olarak çalışır.

PROJENİN DURUMU
OTCenter geliştirme aşamasındadır. Bugüne kadar yalnızca kendi simülatörleriyle denendi, gerçek bir cihazla denenmedi. Üretimdeki makinelerde kullanmayın. İçinde sanal cihazlardan oluşan bir demo fabrika vardır; hiçbir şey bağlamadan gezebilirsiniz.

FABRİKAYI GÖRÜN
• Cihazlarınızı kat planına ya da bölümlere yerleştirin. Kütüphanede 266 ürün ailesinden 1353 model var, her birinin çizimiyle.
• Çizimdeki lambalar cihazın durumunu gösterir. Arızalar, uyarılar ve kopan bağlantılar olay olarak kaydedilir.
• PLC klemensleri ve kart pinleri canlı yanar. OTCenter yalnızca okur, hiçbir çıkışı değiştirmez.

PROGRAM DEĞİŞİNCE HABERİNİZ OLSUN
• OTCenter, destekleyen cihazlardan programı alır ve aldığı her sürümü saklar.
• Biri programı üreticinin yazılımıyla değiştirirse OTCenter bunu fark edebilir ve önceki sürümle farkını gösterir.
• Birçok cihaz programını ağdan vermez. Onlar için proje dosyalarını siz eklersiniz ya da OTCenter mühendislik bilgisayarındaki klasörü izler.
• Bir mühendis, saklanan bir programı OTCenter kitaplığını kullanan ESP kartına ağdan yükleyebilir. Bu şimdiye kadar yalnızca sanal bir kartla denendi. Bir mühendis makinenin güvenli olduğunu onaylarsa eski bir sürümü bazı denetleyicilere geri de yükler. Bu yalnızca simülatörde denendi.

PANELLER VE HAFIZA KARTLARI
• Operatör panelinin ekranını VNC ile izleyin. Kontrolü almak ayrı yetki ister ve kaydedilir.
• Hafıza kartının imajını alın ve geri yazın.
• Bazı panellerden reçete ve kayıt dosyalarını toplayın.

YEDEKLERİ KORUYUN
• Bütün yedeklerin ikinci kopyasını başka bir diskte ya da NAS'ta tutun; oradan tek bir dosyayı da bütün kurulumu da geri getirin.

BAĞLANTILAR
S7, SLMP, FINS, FEnet, EtherNet/IP, Modbus TCP, FTP, SSH, MQTT ve başka protokoller için sürücüler var. Her cihaz aynı şeyi vermez: kimi programını ve canlı değerlerini, kimi yalnızca durumunu verir. Program bunu her model için, ne kadar denendiğiyle birlikte gösterir.

VERİLERİNİZ
Verileriniz kendi bilgisayarlarınızda kalır. Bulut ve reklam yoktur, bizde hesap açmanız gerekmez. OTCenter günde bir kez GitHub'a yeni sürüm olup olmadığını sorar; bu, ayarlardan kapatılabilir. Cihazların parolaları ve okuma korumaları hiçbir zaman aşılmaz.

NE KURULUR
Kurulum yönetici yetkisi ister ve iki Windows hizmeti ekler. Biri sunucudur, kimse oturum açmasa da cihazları izler. Diğeri hafıza kartları ve güncellemeler içindir, yalnızca gerekince çalışır. OTCenter başta yalnızca kurulu olduğu bilgisayarda açılır; bir yönetici diğer bilgisayarlara izin verebilir.

OTCenter ücretsizdir. Kaynak kodu AGPL-3.0-or-later lisansıyla açıktır.
```

## What's new in this version · Bu sürümdeki yenilikler

Sınır: 1500 karakter. Şimdi: 0.

İlk gönderimde boş kalır. Sonrakilerde `docs/surumler/<sürüm>.tr.md` satırları yazılır.

```text
```

## Product features · Ürün özellikleri

Sınır: 20 satır, satırda 200 karakter. Şimdi: 13 satır, en uzunu 70.

Her satır ayrı bir alana.

```text
PLC, operatör paneli, endüstriyel bilgisayar ve IoT kartları tek yerde
Kat planı üzerinde cihazlar, 1353 modelin her biri için bir çizim
Cihazların durumu, arıza ve uyarı kayıtları
Canlı giriş ve çıkışlar; yalnızca okunur, değiştirilmez
Okumaya izin veren cihazların programları, sürüm sürüm
Bir programın iki sürümü arasındaki fark
Saklanan programı ESP kartına yükleme, yalnızca mühendis yetkisiyle
VNC ile panel ekranları, kontrol yalnızca yetkiyle
Hafıza kartının imajını alma ve geri yazma
Yedeklerin başka bir diskte ya da NAS'ta ikinci kopyası
Kullanıcı yetkileri ve kimin ne yaptığının kaydı
Donanım olmadan denemek için sanal cihazlı demo fabrika
Kendi bilgisayarınızda çalışır, bulut gerekmez
```

## Short description · Kısa açıklama

Sınır: 270 karakter. Şimdi: 258.

```text
Fabrikadaki PLC'leri, operatör panellerini, endüstriyel bilgisayarları ve IoT kartlarını izler, programlarının sürümlerini saklar. Kendi bilgisayarınızda çalışır. Geliştirme aşamasındadır: yalnızca kendi simülatörleriyle denendi, gerçek cihazlarla denenmedi.
```

## Minimum system requirements · En az sistem gereksinimleri

Sınır: 11 satır, satırda 200 karakter. Şimdi: 4 satır, en uzunu 44.

**Additional system requirements** altında, her satır ayrı bir alana.

```text
Windows 10 veya sonrası, 64 bit (x64)
Kurulum için yönetici yetkisi
1 GB boş disk alanı ve yedekleriniz için yer
İzlenecek cihazlara ağ bağlantısı
```

## Recommended system requirements · Önerilen sistem gereksinimleri

Sınır: 11 satır, satırda 200 karakter. Şimdi: 3 satır, en uzunu 89.

```text
OTCenter penceresi için Microsoft Edge WebView2 Runtime; yoksa OTCenter tarayıcıda açılır
Yedeklerin ikinci kopyası için ikinci bir disk ya da NAS
Cihazların kesintisiz izlenmesi için hep açık kalan bir bilgisayar
```

## Search terms · Arama terimleri

Sınır: 7 satır, satırda 40 karakter. Şimdi: 7 satır, en uzunu 22.

Her satır ayrı bir alana. Üretici adı yazılmaz: Mağaza burada başka ürünlerin adına izin vermiyor (ilke 10.1.3).

```text
PLC yedekleme
PLC izleme
panel ekranı izleme
endüstriyel otomasyon
fabrika cihaz yönetimi
IoT cihaz izleme
program sürüm geçmişi
```

## Copyright and trademark info · Telif hakkı ve markalar

Sınır: 200 karakter. Şimdi: 166.

```text
© 2026 Ubden®. Ürün ve marka adları sahiplerinindir, yalnızca hangi cihazların kastedildiğini belirtir. Üreticilerle bağlantımız yoktur ve onların onayı alınmamıştır.
```

## Applicable license terms · Lisans koşulları

Sınır: 10000 karakter. Şimdi: 667.

```text
OTCenter, GNU Affero Genel Kamu Lisansı'nın 3. sürümü ya da isterseniz daha sonraki bir sürümü (AGPL-3.0-or-later) altında özgür yazılımdır. Lisansın koşullarına uyarak kullanabilir, inceleyebilir, değiştirebilir ve başkalarına verebilirsiniz. Yasaların izin verdiği ölçüde hiçbir garanti verilmez.

Lisans: https://www.gnu.org/licenses/agpl-3.0.html
Kaynak kodu: https://github.com/ubden/otcenter

Kurulumdan sonra lisans C:\Program Files\OTCenter klasöründe LICENSE.txt adıyla bulunur. OTCenter'ın kullandığı kütüphanelerin lisansları aynı klasördeki THIRD-PARTY-LICENSES.txt ve RUST-LIBRARY-LICENSES.html dosyalarındadır. Geçerli olan, lisansın İngilizce metnidir.
```

## Developed by · Geliştiren

Sınır: 255 karakter. Şimdi: 6.

```text
Ubden®
```

## Screenshot captions · Ekran görüntülerinin altyazıları

Sınır: 10 satır, satırda 200 karakter. Şimdi: 6 satır, en uzunu 70.

En az bir görüntü zorunlu, dört ve üstü daha iyi, en çok on: PNG, 1920 x 1080 güvenli bir boyut. Görüntüler yayımlanan programdan, arayüz Türkçe ve demo fabrika açıkken alınmalı. Her görüntüye bir altyazı, bu sırayla: Fabrika, bir cihazın sayfası, Program geçmişi, Giriş / çıkış, Kütüphane, Ekran.

```text
Demo fabrikanın cihazları kat planında. Lambalar durumlarını gösterir.
Bir cihazın sayfası: durumu, yanıt süresi ve kimliği.
Program geçmişi: bir programın iki sürümü arasındaki fark.
Bir cihazın giriş ve çıkışları, çizimi üzerinde canlı.
Kütüphane: her model için bir çizim.
Bir operatör panelinin ekranı, VNC ile izlenirken.
```
