# Schneider UMAS (Modbus işlevi 0x5A, TCP 502)
**Denetim:** 2026-12-29, ikinci okuma. Kayıttan alınan on çerçeve, yeniden indirilen PCAP ile bayt bayt aynı; bütün MBAP uzunlukları yeniden hesaplandı. 01–06 kaymaları PLC4X `umas.mspec`, RP kodu ve LIRAS metniyle; ret kodları KASP ve BH24 ile; Engineering Link kipleri SIBER ve FW580 ile; kod adları kushfj, yanissec, biero-el-corridor, PLC4X ve KASP listeleriyle; komutların yan etkisi Cisco Talos duyurularıyla karşılaştırıldı. **Yeni bulgu: "okuma" sayılan bazı UMAS işlevleri M580'i durdurabilir (bölüm 5).**

Hedef: Modicon M340, M580 ve Premium için yalnız okuyan sürücü ile benzeticisi. Okuma tarihi: 2026-12-29. Gerçek cihazda hiçbir şey denenmedi; bu nota dayanan kanıt düzeyi en çok `documented` olabilir.

İşaretler: **[Ü]** üretici belgesi okundu · **[K]** çalışan bir uygulamanın kaynak kodu ya da gerçek cihaz kaydı okundu · **[T]** topluluk ya da arama özeti · **[B]** kaynaksız kendi bilgim ya da çıkarımım.
Kısaltmalar (künyeler sonda): **PLC4X** Apache PLC4X, **PCAP** znpa-umas gerçek M340 kaydı, **RP** Redpoint `modicon-info.nse`, **LIRAS** "Liras en la red" yazı dizisi, **KASP** Kaspersky ICS CERT 2022, **BH24** Black Hat EU 2024 bildirisi, **SIBER** ve **FW580** Schneider belgeleri, **MB** bu klasördeki `modbus-haritalari.md`.

**Temel uyarı:** Schneider UMAS'ın bayt düzenini yayımlamaz; [Ü] işaretli hiçbir satır çerçeve baytı vermez [B: aramada bulunmadı]. Bu nottaki bayt bilgisi birkaç tersine çözümlemeye (birbirinden ne ölçüde bağımsız oldukları belli değil) ve tek bir gerçek kayda dayanır. Kayıt 2017'de tek bir CPU ile alınmıştır: BMX P34 20302, yazılım 2.60. M580 ve Premium için gerçek kayıt bulunamadı.

## 1. Kapsam
| Aile | UMAS okuma durumu | Not |
|---|---|---|
| M340 (BMX P34) | 01, 02, 03/00, 04, 06 kayıtla doğrulandı [K PCAP] | Oturum anahtarı 2.7'de, uygulama parolası 3.01'de değişti [T KASP] |
| M580 (BME P58, BME H58) | PLC4X destekli sayar, ama belgesinde yakalanmış sınama verisi olmadığını yazar [K PLC4X] | 4.20 ve sonrasında 502 kapalı olabilir, aşağıya bakın |
| Premium (TSX P57) | LIRAS yalnız Premium'a özgü 39, 70, 71, 73 kodlarını anlatır [T]; hepsi burada yasaktır | 02 ve 04 yanıt düzeni **bilinmiyor**. Düzen tutmuyorsa alan üretme |
| Quantum | PLC4X listesinde [K] | Bu sürücünün hedefi değil |
| M221 | Aynı işlev kodunu başka gövdeyle kullanır [K kushfj] | Kapsam dışı: 02 yanıtı buradaki düzene uymuyorsa `Unsupported` |

- **Taşıma:** Modbus TCP, port 502. USB ve seri hat üzerinden de taşınır [T LIRAS]; sürücü yalnız TCP kullanır.
- **Bağlantı sayısı:** UMAS ayrı bir port açmaz, Modbus sunucusunun bağlantılarından birini harcar. M340 için 32 sunucu bağlantısı ve erişim listesi, M580 için tarama başına istek sınırı MB'de yazılıdır [Ü, MB üzerinden].
- **Eşzamanlılık:** bağlantı başına tek açık istek; PLC4X de böyle çalışır [K].
- **Açılması gereken ayar:** M340 ve 4.20 öncesi M580'de ayrı bir UMAS anahtarı bulunmadı. Erişim denetimi (Access Control) açıksa sunucunun IP'si listede olmalıdır [Ü MB].

**M580 Engineering Link Mode** (yazılım 4.20 ile geldi, yalnız standart CPU; Safety CPU'lar 4.20'yi almaz [Ü FW580 s.11]) [Ü SIBER s.99-101]:

| Kip | 502 üzerinden UMAS | Sürücü için sonuç |
|---|---|---|
| Full Access | kabul | okuma denenir |
| Filtered | SCADA ve OFS için kabul; Control Expert şifresiz yalnız izleme kipinde bağlanır | okuma beklenir, belge yalnız OFS'i adıyla anar |
| Enforced | **kabul edilmez**; yalnız HTTPS 443 | bağlantı ya da yanıt yok. `Unreachable`, iletide Enforced olasılığı söylenir |

SIBER hem Filtered hem Enforced için "default" yazar; FW580 s.11 varsayılanı Filtered verir. Belgeler çelişiyor: varsayılana güvenme. 443 üzerindeki kanalın içeriği belgelenmemiştir; sürücü orada durur.

## 2. Çerçeve
Zarf (MBAP) büyük uçlu, UMAS gövdesi **küçük uçlu** [K PLC4X, PCAP].

### 2.1 İstek
| Kayma | Uzunluk | Alan | Değer |
|---|---|---|---|
| 0 | 2 | işlem no | sayaç; yanıtta aynen döner |
| 2 | 2 | protokol no | `00 00` |
| 4 | 2 | uzunluk | kayma 6'dan başlayarak kalan bayt sayısı |
| 6 | 1 | birim no | `00` [K PCAP]. M340'ın Modbus birim numarası yoktur ve ayarlanamaz [Ü FAQ220396] |
| 7 | 1 | Modbus işlevi | `5A` |
| 8 | 1 | oturum baytı | bu sürücüde **her zaman `00`** |
| 9 | 1 | UMAS işlevi | bölüm 5'teki liste |
| 10 | n | veri | işleve göre |

### 2.2 Yanıt
| Kayma | Uzunluk | Alan | Değer |
|---|---|---|---|
| 0–6 | 7 | MBAP | istekle aynı düzen |
| 7 | 1 | Modbus işlevi | `5A` |
| 8 | 1 | oturum baytı | isteğinkiyle aynı [K PCAP] |
| 9 | 1 | sonuç | `FE` başarı, `FD` hata |
| 10 | n | gövde | istenen işleve göre |

- **Yanıt hangi işleve ait olduğunu söylemez.** Eşleme işlem numarasıyla yapılır; tek açık istek kuralı bu yüzden şarttır.
- **Uzunluk sınırı:** MBAP uzunluk alanı 1022'ye çıkabilir (kayıtta `03 FE`, bütün çerçeve 1028 bayt) [K PCAP]. Modbus TCP'nin 260 bayt sınırını uygulayan bir çözücü geçerli UMAS yanıtını reddeder. İzinli işlevlerin görülen en uzun yanıtı 76 bayttır.
- En kısa başarı yanıtı 10 bayttır (gövdesiz).

### 2.3 Hata biçimleri
| Çerçeve | Anlam | Sürücü sonucu |
|---|---|---|
| `DA` + `01` (kayma 7, 8) | UMAS yok; RP bu durumu "desteklenmiyor" sayar [K RP] | `Unsupported` |
| `DA` + `04` | İmza isteyen bir komut imzasız geldiğinde görülmüş [T BH24]. İzinli komutlarda beklenmez | `Protocol`, kod iletiye yazılır |
| `DA` + başka kod | standart Modbus hata kodu [K PLC4X] | `Protocol` |
| `5A 00 FD` + `81 80 80 51 12 00 04 00 00 00` | PLC başka IP tarafından rezerve; 40 komutuna yanıt olarak görülmüş [T LIRAS] | `Precondition` |
| `5A 00 FD` + başka baytlar | ayrıntı çözülmemiş; yayımlanmış kod listesi bulunamadı. PLC4X yorumunda M580'in 22 işlevine `A1A1` hatası verdiği yazar [K], anlamı bilinmiyor | `Protocol`; ham baytlar saklanır, neden uydurulmaz |

### 2.4 Oturum baytı
- `00`: rezervasyonsuz hizmet oturumu. Rezervasyon istemeyen işlevler bununla çalışır [T KASP; K PCAP, PLC4X].
- Başka değer: `10` ile rezervasyon alan istemciye PLC'nin verdiği anahtar. M340 2.7 öncesinde sabit `01`, 2.7 ve sonrasında bağlantıya göre değişen tek bayt [T KASP]. Kayıtta `50` verilmiş [K PCAP].
- Aynı anda tek rezervasyon vardır [T LIRAS, KASP]. Sürücü rezervasyon almaz, dolayısıyla anahtar tutmaz. `00` dışında oturum baytı gönderen kod yolu bulunmamalıdır.

### 2.5 Rezervasyon gerekir mi
| İşlev | Kayıtta rezervasyon **öncesinde** `00` ile yanıt verdi mi [K PCAP] | RP rezervasyonsuz kullanıyor mu [K RP] |
|---|---|---|
| 01, 02, 03/00, 04 | evet | evet |
| 06 | hayır: `00` ile yanıt verdi, ama o sırada aynı istemcinin rezervasyonu vardı | evet |

**Çelişki:** KASP listesi 01, 02, 04 ve 06'yı "rezervasyon isteyen" başlığı altında verir (M340 3.30, uygulama parolasız); aynı belge bu grubu "PLC'yi değiştiren işlevler" diye tanımlar, ki bunlar değiştirmez. PLC4X, RP ve kayıt tersini gösterir. Bu notta rezervasyonsuz kabul edilir; 3.30 üstünde `FD` gelirse sürücü rezervasyon almaz, durur.

## 3. Bilgi toplama

### 3.1 Kimlik: 02 PlcIdent
İstek verisi yok. Yanıt gövdesi (kayma 0 = `FE`'den sonraki ilk bayt) [K PLC4X; RP aynı kaymaları okur; PCAP uyuyor]:

| Kayma | Uzunluk | Alan | Kayıttaki değer | Not |
|---|---|---|---|---|
| 0 | 2 | range | `06 30` | LIRAS iki bayt okur; ikinci bayt `30` M340 türü [T] |
| 2 | 4 | ident | `01 07 00 00` | anlamı bilinmiyor |
| 6 | 2 | model | `00 00` | |
| 8 | 2 | **yazılım sürümü** | `60 02` | küçük uçlu 0x0260, onaltılık basamaklar okunur: **2.60**. `10 02` = 2.10 |
| 10 | 2 | yama | `00 00` | |
| 12 | 2 | iç sürüm | `04 00` | adlandırma kaynaklar arasında farklı |
| 14 | 2 | donanım | `06 01` | aynı |
| 16 | 4 | "crashCode" | `07 01 00 00` | LIRAS başka ad verir |
| 20 | 2 | bilinmiyor | `00 00` | |
| 22 | 1 | ad uzunluğu N | `0D` | |
| 23 | N | **CPU adı**, ASCII | `BMX P34 20302` | PLC4X buna "hostname" der, içerik CPU türüdür |
| 23+N | 1 | bellek bankası sayısı | `02` | |
| 24+N | 8 × n | banka: tür 1, folio 1, durum 2, boy 4 | `01 01 00 00 00 00 40 00` ; `04 01 00 00 00 00 7C 02` | tür `01` CPU belleği, `04` SD kart [T LIRAS] |

`Identity` eşlemesi: `vendor` = Schneider Electric; `model` = ad metni; `firmware` = kayma 8; `order_code` = ad metninin boşluksuz biçimi, yalnız `BMX`/`BME`/`TSX` ile başlıyorsa [B]; `serial` **yok**; `hardware` boş bırakılır, ham kayma 12–19 `extra`'ya yazılır. M580'de FC43 üretici belgelidir (MB) ve önceliklidir: ikisi de alınır, farklıysa farklılık gösterilir. M340'ın FC43'ü Ethernet'te yanıtladığı üretici belgesinde yazmıyor, ama gerçek yanıt örneği var (`BMX P34 2020`, `v2.6`) [T Shadowserver, MB]. **FC43 ağ modülünün kimliğini de verebilir:** RP'nin örnek çıktısında ağ modülü BMX NOE 0100, CPU ise BMX P34 2000'dir [K RP]. FC43 metni `BMX NOE`/`BME NOC` gibi bir modülse CPU kimliği yalnız 02'den alınır.

### 3.2 Kimlik eki: 01 InitComms
İstek verisi `00`. Yanıt gövdesi [K PLC4X, PCAP]:

| Kayma | Uzunluk | Alan | Kayıttaki değer |
|---|---|---|---|
| 0 | 2 | en büyük çerçeve | `FD 03` = 1021 (LIRAS 1022 yazar) |
| 2 | 2 | "firmwareVersion" | `00 06` |
| 4 | 4 | bilinmiyor | `00 00 32 00` |
| 8 | 4 | iç kod | `00 00 00 00` |
| 12 | 1 | ad uzunluğu | `00` |
| 13 | N | **rezervasyonu tutan istemcinin adı** [T LIRAS] | boş |

- **Kayma 2'yi sürüm diye gösterme:** kayıtta 6.0 okunur, oysa 02 aynı cihaz için 2.60 verir.
- PLC4X ad alanına "hostname" der. LIRAS'a göre alan yalnız PLC rezerve iken doludur ve mühendislik bilgisayarının adıdır. Kullanışlı bilgi: "PLC'ye şu an X bağlı". `extra`'ya konur; kişisel ad içerebilir.
- İlk sürüm için zorunlu değil; 02 öncesinde 01 göndermek gerekmiyor: kayıtta görülen ilk UMAS isteği 02'dir [K PCAP].
- **İlk sürümde gönderilmemesi önerilir, M580'de hiç.** M580 SV2.80'de aynı bilgiyi veren HTTP arayüzü, rezervasyon adı aşırı uzunken CPU'yu hataya düşürmüştür [T TALOS-2019-0866]. UMAS 01'in kendisi için böyle bir duyuru bulunmadı; bu "güvenli" demek değildir, yalnız "bulunmadı" demektir.

### 3.3 Kimlik eki: 06 CardInfo
İstek verisi `00` (Control Expert kaydı) ya da `06` (RP) [K]. Sürücü `00` gönderir. Yanıt: 6 bayt bilinmiyor, 1 bayt uzunluk (`0B`), kart türü metni ve `00` son bayt: `BMXRMS008MP`. Kayıtta uzunluk sıfır baytını **saymaz**. Kart yokken gelen yanıt bilinmiyor: uzunluk 0, kısa gövde ve `FD` üçü de "kart bilgisi yok" sayılır, sağlık uyarısı üretilmez.

### 3.4 Sağlık: 04 PlcStatus
İstek verisi yok. Yanıt gövdesi:

| Kayma | Uzunluk | Alan | Kayıttaki değer |
|---|---|---|---|
| 0 | 1 | bilinmiyor | `02` |
| 1 | 2 | bilinmiyor | `86 80`; rezervasyon varken `8E 80` |
| 3 | 1 | 32 bitlik blok sayısı n | `06` |
| 4 | 4 × n | bloklar, küçük uçlu | 24 bayt |
| 4+4n | kalan | ek durum baytları | 38 bayt; tüm gövde 66 bayt |

- **Çelişki:** PLC4X tanımı (`umas.mspec`, 04 yanıtı yorumu) ek baytların yalnız M580'de bulunduğunu, M340'ta olmadığını söyler. Gerçek M340 kaydında 38 ek bayt vardır. Çözücü ek baytları her ailede **isteğe bağlı** saymalı, uzunluğa göre davranmalıdır.
- **Çalışma durumu** [T LIRAS, **tek kaynak**]: gövdenin **sondan altıncı** baytı; düşük iki bit `01` = durmuş, `10` = çalışıyor. Kayıtta bu bayt `01`'dir (gövde kayması 60) ve kayıt boyunca değişmez; durum değişimi hiç kaydedilmemiştir. Komşu bayt (sondan beşinci) da `01`'dir, yani bir kayma hatası bu kayıtla fark edilmez.
- **Uygulama kuralı:** `RunMode` ilk sürümde her ailede `Unknown` kalır; bağımsız ikinci kaynak yoktur ve yanlış "çalışıyor" bilgisi boş alandan kötüdür. M340'ta 04 yanıtının tamamı ham olarak `extra`'ya (`umas_04`) yazılır, "durmuş/çalışıyor" sözcüğü yazılmaz: kimlik saatte bir yenilenir, eski bir "durmuş" bilgisi birini çalışan makineye gönderebilir. Tek bir gerçek M340'ta RUN ve STOP görüldüğünde kural değişir.
- Kayma 1'in 3. biti rezervasyonla birlikte açılıyor (`86` → `8E`) [B: tek kayıttan çıkarım]. `extra` bilgisi olabilir, uyarı üretmez.
- **UMAS ile hata listesi, pil, sıcaklık, tarama süresi okunamaz.** 58 işlevi tanı arabelleğine istemci kaydeder ve onay verebilir [T LIRAS]: yasaktır. Modbus yolu da bunu bugün kapatmıyor: MB, M340 ve M580'de `%S`/`%SW` için erişim belgesi bulamadı.

### 3.5 Değişiklik izi
İki izinli yanıttan toplanır; hiçbiri üretici tarafından "program sağlaması" diye tanımlanmamıştır: **`confidence` her zaman `Hint`**.

**a) 04 blokları.** LIRAS, 3 ve 4 numaralı blokların (0'dan sayarak) toplamını `mAppliCheckSum` adıyla verir [T]; PLC4X'in Python sürümü aynı toplamı "project CRC" olarak kullanır ve değişince değişken listesini yeniler [K]. Aynı projenin Java ve Go sürümleri bunun yerine 20 ile bellek okur [K]; 20 burada yasaktır. Python sürümü de bağlanırken 20 gönderir [K]: PLC4X'in açılış dizisi örnek alınmaz.
- Toplam alma: iki değer ayrı saklanırsa bilgi kaybolmaz ve taşma sorusu doğmaz [B].
- Kayıttaki blok değerleri yazarlarınca temizlenmiştir (`DE AD BE EF`, `CA FE BA BE`); 1, 3 ve 4 aynı görünür. Hangi bloğun neyi temsil ettiği bu kayıttan çıkarılamaz.
- Control Expert'in gösterdiği uygulama imzaları ile bu bloklar arasındaki eşleme bilinmiyor.

**b) 03/00 ProjectInfo.** İstek verisi `00`. M340 yanıt gövdesi [K RP, PCAP]:

| Kayma | Uzunluk | Alan | Kayıttaki değer |
|---|---|---|---|
| 0, 9 | 9 + 9 | bilinmiyor, iki kez aynı | `05 08 00 00 2E 00 02 00 00` |
| 18 | 8 | zaman 1 | `03 35 30 0D 0A 05 E1 07` |
| 26 | 8 | zaman 2; RP "son değişiklik" diye bunu basar | aynı |
| 34 | 3 | sürüm; RP 36.35.34 sırasıyla basar | `01 00 00` = 0.0.1 |
| 37 | 1 | bilinmiyor | `00` |
| 38 | 1 | ad uzunluğu, `00` dahil | `08` |
| 39 | N | proje adı | `Project` + `00` |

- Zaman düzeni: haftanın günü 1, saniye 1, dakika 1, saat 1, gün 1, ay 1, yıl 2 (küçük uçlu). **Düz ikilik sayı, BCD değil.** Örnek: 2017-05-10 13:48:53; hafta günü 3 = çarşamba, takvimle uyuşur (pazartesi = 1).
- Saat dilimi yok; mühendislik bilgisayarının yerel saati olduğu sanılıyor [B]. Metin olduğu gibi gösterilir, UTC'ye çevrilmez.
- 01, 02, 03 alt kodlarının içeriği çözülmemiş, 04 alt kodu bellek blok listesidir [K PCAP]; gerekmedikleri için gönderilmez.

**Önerilen `Fingerprint`:** `method` = `umas-status-blocks+project-info`; `parts` = `block3`, `block4` (onaltılık), `project_name`, `project_version`, `project_stamp1`, `project_stamp2`; `value` = bu parçaların birleşiminin özeti [B]. Hangi zamanın son değişiklik olduğu kesin olmadığından ikisi de sayılır. Öteki bloklar `parts`'a da yazılmaz: çalışırken sabit kaldıkları bilinmiyor, sunucu ise parçaları da karşılaştırır. Ham değerleri kimliğin `umas_04` alanındadır.
- "Değişti" → yedek almaya değer. "Değişmedi" → **programın aynı olduğunu kanıtlamaz**; arayüz metni bunu söylemeli.
- Çevrimiçi değişikliğin (online modification) bu alanları ne zaman güncellediği bilinmiyor.

### 3.6 Program okuma
**Yok, sürücü burada durur: `Unsupported`.** Uygulamayı PLC'den almak 33, 34, 35 dizisini ister; bu dizi rezervasyonlu oturumda yürür [T KASP, LIRAS]. Rezervasyon mühendisi dışarıda bırakır, yarım kalan aktarım PLC'de açık iş bırakabilir [B]. Ayrıca gelen şey `.APX` ikili uygulamasıdır; düzenlenebilir proje yalnız kullanıcı onu PLC'ye koymuşsa bulunur [B].
- **İlk sürümde `capture` da PLC'ye sormadan `Unsupported` döner:** `ArtifactClass` içinde tanı eki sınıfı yok, programı içermeyen bir kayıt da yedek sanılabilir. Aşağıdaki satır böyle bir sınıf eklenirse geçerlidir.
- `capture`: yalnız `identity` ve 02/03/04 ham yanıtları `Configuration` sınıfında değil, **tanı eki** olarak saklanır. `included` boş, `missing` = "program: Control Expert ile alınmalı", `restorable` = hayır.
- Program için yol: kullanıcının Control Expert ile aldığı `.STU`/`.STA`/`.ZEF` dosyasının içe aktarılması [B].

## 4. Örnek çerçeveler
"PCAP" satırları gerçek M340 kaydından alındı; uzunluk alanları betikle denetlendi. Proje adı, istemci adı ve sağlama değerleri kaydın yazarlarınca değiştirilmiştir.

| No | Ne | Çerçeve | Kaynak |
|---|---|---|---|
| 1 | 02 istek | `CC B2 00 00 00 04 00 5A 00 02` | PCAP |
| 1y | BMX P34 20302, 2.60, iki banka | `CC B2 00 00 00 39 00 5A 00 FE 06 30 01 07 00 00 00 00 60 02 00 00 04 00 06 01 07 01 00 00 00 00 0D 42 4D 58 20 50 33 34 20 32 30 33 30 32 02 01 01 00 00 00 00 40 00 04 01 00 00 00 00 7C 02` | PCAP |
| 2 | 01 istek | `CC B3 00 00 00 05 00 5A 00 01 00` | PCAP |
| 2y | 1021 bayt, rezervasyon yok | `CC B3 00 00 00 11 00 5A 00 FE FD 03 00 06 00 00 32 00 00 00 00 00 00` | PCAP |
| 2y | aynı, `ENG-WKSTN1` rezerve etmiş | `CC B3 00 00 00 1B 00 5A 00 FE FD 03 00 06 00 00 32 00 00 00 00 00 0A 45 4E 47 2D 57 4B 53 54 4E 31` | **elle kuruldu**, LIRAS anlatımına göre; iç kod gerçekte değişir |
| 3 | 03/00 istek | `CC B5 00 00 00 05 00 5A 00 03 00` | PCAP |
| 3y | "Project", 0.0.1, 2017-05-10 13:48:53 | `CC B5 00 00 00 33 00 5A 00 FE 05 08 00 00 2E 00 02 00 00 05 08 00 00 2E 00 02 00 00 03 35 30 0D 0A 05 E1 07 03 35 30 0D 0A 05 E1 07 01 00 00 00 08 50 72 6F 6A 65 63 74 00` | PCAP |
| 4 | 04 istek | `CC BA 00 00 00 04 00 5A 00 04` | PCAP |
| 4y | altı blok, durum baytı `01` (durmuş) | `CC BA 00 00 00 46 00 5A 00 FE 02 86 80 06 DE AD BE EF CA FE BA BE 00 00 00 00 CA FE BA BE CA FE BA BE 03 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 80 00 00 00 00 00 00 00 00 00 00 00 00 01 08 04 00 01 01 00 00 FA 00` | PCAP |
| 4y | aynı, durum baytı `02` (çalışıyor) | `CC BA 00 00 00 46 00 5A 00 FE 02 86 80 06 DE AD BE EF CA FE BA BE 00 00 00 00 CA FE BA BE CA FE BA BE 03 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 80 00 00 00 00 00 00 00 00 00 00 00 00 01 08 04 00 02 01 00 00 FA 00` | **elle kuruldu**; yalnız LIRAS yorumu |
| 5 | 06 istek | `CC CD 00 00 00 05 00 5A 00 06 00` | PCAP |
| 5y | kart BMXRMS008MP | `CC CD 00 00 00 17 00 5A 00 FE 01 00 01 01 A1 00 0B 42 4D 58 52 4D 53 30 30 38 4D 50 00` | PCAP |
| 6h | UMAS yok | `00 01 00 00 00 03 00 DA 01` | **elle kuruldu**, RP davranışına göre |
| 7h | başka istemci rezerve etmiş | `00 09 00 00 00 0E 00 5A 00 FD 81 80 80 51 12 00 04 00 00 00` | gövde LIRAS; zarf **elle kuruldu**. LIRAS'ta 40'a yanıttır, izinli komutlara geldiği görülmedi |

**Benzetici için:** 1y, 2y, 3y, 4y, 5y aynen döner, işlem numarası istekten kopyalanır. İzin listesinde olmayan her işlev, `00` dışında her oturum baytı ve bölüm 5'teki biçimden sapan her istek gövdesi sınamayı düşürmelidir. M580 benzeticisi kurulursa yanıtları tümüyle elle kurulmuş olur ve bu nottan doğrulanamaz; M580 için kanıt `simulated` diye yükseltilmemelidir.

## 5. İzinli komutlar
İzin listesi işlev koduyla **birlikte istek gövdesini de** denetler; oturum baytı `00` olmak zorundadır.

| İzinli | Tam UMAS isteği (`5A`'dan başlar) | Yan etki |
|---|---|---|
| 01 InitComms (**ilk sürümde kapalı**, bölüm 3.2) | `5A 00 01 00` | UMAS üzerinden bilinen yok. Rezervasyon almaz: kayıtta sonraki istekler yine `00` ile sürer [K PCAP]. Mühendis oturumuna etkisi belgelenmemiş; isteğe bağlı tutulur |
| 02 PlcIdent | `5A 00 02` | Bilinen yok |
| 03 ProjectInfo, yalnız alt kod 00 | `5A 00 03 00` | Bilinen yok |
| 04 PlcStatus | `5A 00 04` | Bilinen yok. Control Expert bunu 0,3 saniyede bir gönderir [T LIRAS]; rezervasyonu olan oturumu ayakta tutar, `00` oturumunda tutacak bir şey yoktur [B] |
| 06 CardInfo | `5A 00 06 00` | Bilinen yok |

"Bilinen yok" = Talos duyurularında, LIRAS, KASP ve BH24'te bu işlevler için olumsuz etki bulunmadı. Üretici bunu hiçbir yerde söylemez [B]. İstek gövdesi yukarıdaki sabit baytlardan bir bayt bile sapmamalıdır.

Ortak yan etki: Modbus sunucusunda **bir TCP bağlantısı** dolar. Aç, sor, kapat. Aynı cihaza ikinci paralel UMAS bağlantısı açılmaz; Modbus sürücüsüyle aynı anda çalıştırılmaz [B].

**Okuma işlevi zararsız demek değildir.** Cisco Talos, M580 (SV2.70 ve SV2.80) için UMAS işlevlerinin CPU'yu kurtarılamaz hataya düşürdüğünü yayımladı: haberleşme ve proses mantığı durur, CPU ancak **enerjisi elle kesilip verilerek** geri gelir [T]. Etkilenenler arasında **okuma** işlevleri vardır:

| Kod | Tür | Duyuru |
|---|---|---|
| **20, 24, 28** | okuma | TALOS-2018-0738, TALOS-2019-0806, TALOS-2019-0764 |
| **33, 34** | program okuma dizisi | TALOS-2018-0736 |
| **65** | hata ayıklama okuması | TALOS-2019-0765 |
| 22 | okuma; bilgi sızması | TALOS-2019-0769 |
| 11, 21, 23, 25, 29, 60, 6D | yazma, rezervasyon, hata ayıklama, parola | TALOS-2018-0735, 2019-0767, 2019-0770, 2019-0768, 2019-0807, 2019-0766, 2019-0763 ve 2018-0737 |

Bu tabloda olmayan M580 duyurularına da bakıldı: TALOS-2018-0741, 2019-0808, 0823 ve 0847 kendi sayfasından, 2018-0739, 0740, 0742, 0743 ve 0745 [Talos'un toplu yazısından](https://blog.talosintelligence.com/vulnerability-spotlight-multiple-63063210e63ef5e7e1ec3130/). Bellek ve program okuma ya da yazma, oturum anahtarı deneme, HTTP ve FTP ile ilgilidirler; izinli dört işlevin adı hiçbirinde geçmez.

Sonuç: bilinmeyen bir işlev "yalnız okuyor" diye izin listesine alınmaz, işlev kodları ya da alt kodlar taranmaz, hatalı istek bilerek gönderilmez. Bu sınama yalnız `otc-sim`'e karşı yapılır.

**Asla gönderilmeyecek işlevler** (adlar PLC4X, KASP, LIRAS ve üç Wireshark çözümleyicisinden derlendi [K, T])

| Kod | Ne yapar |
|---|---|
| 10, 11, 12 | rezervasyon al, bırak, ayakta tut |
| 21, 23, 25, 29 | bellek bloğu, değişken, bobin/kelime, fiziksel adres **yazma** |
| 30, 31, 32 | PC'den PLC'ye uygulama aktarımı |
| 33, 34, 35 | PLC'den PC'ye uygulama aktarımı; rezervasyon ister. **M580'i durdurabilir** (yukarıdaki tablo) |
| 36 | SD kartta yedek oluşturma, geri yükleme, karşılaştırma, silme |
| 37 | aktarım öncesi hazırlık |
| 38 | uygulama parolalı cihazlarda imzalı komut zarfı; içinde herhangi bir komut taşıyabilir |
| **40, 41, 42, 43** | **başlat, durdur, ilk duruma getir, takas (yedekli)** |
| 50 | izleme listesi; yazma da taşır |
| 58 | tanı arabelleğine kayıt ve hata onayı |
| 60–66 | hata ayıklama: kesme noktası koyma ve silme, adımlama, çağrı yığını, izin sorusu. **Kesme noktası çalışan programı durdurur** |
| 6C, 6D, 6E | geliştirilmiş rezervasyon, parola doğrulama adımları |
| 71 | giriş/çıkış nesnesine yazma |
| **20, 24, 28** | bellek bloğu, bobin/kelime ve fiziksel adres okuma. **M580'i durdurabilir** (yukarıdaki tablo); 20 ayrıca güvenlik verisinin bulunduğu alanı okuyabilir [T KASP]: **bu sürücüde kesinlikle yasak** |
| 26, 27 | veri sözlüğü. LIRAS 26'yı sözlüğü **açıp kapatan** komut diye anlatır [T], PLC4X okuma için kullanır [K]: çelişki yüzünden yasak |
| 05, 07, 0A, 22, 2A, 39, 51–53, 70, 72–74, 80, 81 ve kalan bütün kodlar | bir bölümü okumadır; gerekmez ve yan etkisi incelenmemiştir |

- **40 ve 41 uyarısı:** uygulama parolası tanımlı değilse M340 bu iki komutu rezervasyonsuz `00` oturumunda da uygular [T KASP]. İzinli 04 ile 40 arasında tek bir yazım hatası vardır; sabitler adlandırılmalı ve engelleme sınaması 00–FF aralığının tümünü taramalıdır (yalnız benzeticiye karşı).
- **Onluk/onaltılık tuzağı:** iki açık çözümleyici (yanissec, biero-el-corridor) tablolarında 0x40/0x41 yerine onluk 58 ve 59 anahtarlarını kullanır [K]; o değerler 0x3A ve 0x3B'dir. Kod tablosu bu dosyalardan kopyalanmamalıdır.
- **30–35 yönü:** bütün kaynaklar 30–32'yi PC'den PLC'ye, 33–35'i PLC'den PC'ye sayar, ama adlar ters düşer: KASP ve kushfj 30'a "download", LIRAS, yanissec, biero-el-corridor ve PLC4X "upload" der [K, T]. "Upload" sözcüğüne bakarak kod seçilmez; hepsi yasaktır.
- Aynı bağlantıdan standart Modbus işlevleri gönderilmez; onların izin listesi MB'dedir.

## 6. Korumalı cihaz
| Koruma | Ne değişir | İzinli komutlarda görünür mü |
|---|---|---|
| Application Password (M340 3.01 ve sonrası; M580) [T KASP] | Ayrıcalıklı komutlar 32 baytlık imza taşıyan 38 zarfına girer | Belirti belgelenmemiş. Parola tanımlıyken 01–06'nın yanıt verip vermediğini gösteren kayıt bulunamadı |
| Kapatılan açıklar: M340 3.50, M580 4.10 [T KASP; Ü FW580: 4.10 "UMAS security", CVE-2022-45788] | Rezervasyon ve imza denetimi sertleşti | Okuma komutlarına etkisi yazılmamış |
| "Data Protection", veri deposu parolası [Ü SIBER s.20-22] | FTP (4.01 öncesi) ya da HTTPS (4.01 ve sonrası) erişimini korur | Hayır; UMAS dışında |
| Bölüm ve altyordam parolası, Safety alanı parolası [Ü SIBER] | Control Expert'te görüntüleme ve değişiklik | Hayır; 01–06 bunu bildirmez |
| Engineering Link Mode Enforced | 502 kabul edilmez | Bağlantı reddi ya da sessizlik; hangisi olduğu yazılmamış |
| Access Control listesi | IP listede değil | Bağlantı kurulamaz [Ü MB] |

Kural:
- Sürücü **parola sormaz ve göndermez**; parola isteyen hiçbir komut izin listesinde yoktur.
- Parola konmuş olduğunu gösteren güvenilir bir alan bulunamadı. Sürücü "korumasız" da demez; "UMAS'tan anlaşılamıyor" der.
- İzinli bir komuta `FD` gelirse tek deneme yapılır, sonuç ham baytlarla kaydedilir. `Protected` yalnız ret nedeni gerçekten biliniyorsa kullanılır; bugün böyle bir kod bilinmiyor.
- Mühendislik bağlantısının kısıtlı olması hata değildir; kullanıcıya "PLC şifresiz mühendislik bağlantısını kabul etmiyor olabilir" denir, ayarı gevşetmesi önerilmez.

## 7. Emin olunmayanlar
1. **Çalışma durumu baytı** (04, sondan altıncı bayt) yalnız LIRAS'a dayanır. Kayıtta durum değişimi yoktur. Bu yüzden `RunMode` olarak kullanılmaz.
2. **M580 yanıt düzeni.** 02 ve 03 için M340 kaymaları varsayılıyor; RP ve PLC4X aile ayırmadan okuyor, ama gerçek M580 kaydı görülmedi.
3. **Premium** 01–06 yanıtları için hiçbir örnek yok.
4. **Blok 3 ve 4'ün anlamı.** İki kaynak aynı toplamı kullanıyor, ama PLC4X'in bunu LIRAS'tan almış olması mümkün; bağımsız iki kaynak sayılmamalı. Çevrimiçi değişiklikte değişip değişmediği bilinmiyor.
5. **Rezervasyon gereği** KASP ile öteki kaynaklar arasında çelişkili (bölüm 2.5). Kayıt 2.60 sürümündendir; 3.30 ve sonrası denenmedi.
6. 06'nın rezervasyonsuz çalıştığı yalnız RP kodundan; kayıtta istemcinin rezervasyonu vardı.
7. 01 yanıtındaki adın rezervasyon sahibi olduğu yalnız LIRAS'ta yazıyor.
8. `86` → `8E` farkının rezervasyon belirtisi olduğu tek kayıttan çıkarımdır.
9. `FD` ayrıntı baytları: tek bir dizi, tek kaynak. `DA 04` yalnız BH24'te.
10. Banka türleri `01` ve `04`: LIRAS ve kayıt; başka tür değerleri görülmedi.
11. 03 içindeki iki zamanın farkı (oluşturma ve değişiklik mi) bilinmiyor; LIRAS ikisine de değişiklik zamanı der.
12. Filtered kipinde üçüncü taraf bir istemcinin UMAS okumasının OFS gibi kabul edildiği belgeden çıkarımdır; izinli komutların süzülmediği yazılı değil.
13. M580'de 502 kapalıyken davranış (RST mi, sessizlik mi) bilinmiyor.
14. M340'ta birim numarası etkisizdir [Ü FAQ220396]; M580 ve Premium için UMAS'ta `00` dışındaki değerin sonucu bilinmiyor. Sürücü `00` kullanır.
15. Zaman aşımı değeri hiçbir kaynakta yok; öneri 2 saniye, tek yeniden deneme, yeni işlem numarasıyla [B].
16. **02, 03/00, 04 ve 06'nın M580'de güvenli olduğu kanıtlanmadı.** Yalnız olumsuz duyuru bulunmadı. İlk M580 denemesi üretimde olmayan bir cihazda yapılmalıdır.
17. 6C, 27, 2A, 37, 42, 43, 60–66, 72 ve 74 kodlarının adı tek kaynaktan (kushfj) gelir; yalnız yasaklamak için kullanılır.
18. Talos bulgularının hangi yazılım sürümünde giderildiği bu denetimde izlenmedi. Eski sürüm sahada olabilir, bu yüzden yasak sürüme bağlanmaz.

**Henüz yazılmaması gerekenler:** 01 (özellikle M580) · `RunMode` alanı · M580 ve Premium için 02/03/04 çözümü (yalnız ham yanıt saklanır) · program okuma · yukarıdaki tablodaki bütün okuma işlevleri.

## 8. Giriş ve çıkışlar
**Sürücü okumaz; `read_io` PLC'ye sormadan `Unsupported` döner.**
- İzinli dört yanıtta (02, 03/00, 04, 06) giriş ya da çıkış değeri taşıdığı bilinen bir alan yoktur.
- UMAS'ta bellek ve değişken okuduğu bilinen işlevler 20, 22, 24 ve 28'dir. Hepsi yasaktır; 20, 24 ve 28 bir M580'i durdurabilir (bölüm 5).
- Zorlanmış (force) değer de bu yüzden bilinmez.

**Adresler** (ileride başka bir yol bulunursa kullanılacak yazım)
| Yazım | Anlam | Kaynak |
|---|---|---|
| `%Ir.m.c` giriş, `%Qr.m.c` çıkış | r raf, m modülün yuvası, c kanal. Örnek: `%I0.3.5` = raf 0, yuva 3, kanal 5 | r, m, c tanımı ve `%I` yazımı [Ü M340E s.234]; `%Q` aynı kalıpla [B] |
| `%IWr.m.c`, `%QWr.m.c` | sözcük değerleri; kanalın içinde sözcük ve bit numarası da gelebilir | [Ü M340E s.188, 190] |

- Raf ve yuva 0'dan sayılır: kılavuzun örneğinde CPU `[0.0]`, ayrık G/Ç modülü `[0.3]` yerindedir; ilk sayı raf, ikincisi yuvadır [Ü M340E s.76, 256]. Kanalın da 0'dan başladığı ve sayıların onluk olduğu yalnız topluluk kaynaklarında açıkça yazar [T]; X80 modül kılavuzu (35012474) açılamadı.
- Hangi adresin var olduğunu projedeki raf dizilimi belirler. M580'in yerel modülleri topolojik adresle ya da "Device DDT" ile tanımlanabilir, uzak raflar yalnız "Device DDT" kullanır [Ü FA241062]. Bu yüzden modellere fabrika adresi yazılamaz.
- **Olası yol standart Modbus'tır, bu sürücü değil:** M340E s.345 giriş bitlerini okuyan 02 işlevini sayar ve `%I` ile `%IW`yi 1x ve 3x alanlarına eşler [Ü]. Topolojik adresli bir modülün bu alanda görünüp görünmediği ve gereken "State RAM" ayarı doğrulanmadı.

## Kaynaklar
- **PLC4X**: Apache PLC4X, `protocols/umas` tanımı ile plc4py, plc4j ve plc4go UMAS sürücüleri, `develop` dalı. Apache-2.0. https://github.com/apache/plc4x
- **PCAP**: znpa-umas (TU Eindhoven), `tests/traces/modbus_umas.pcap`, 2017-05-23 kaydı. BSD-3-Clause. https://github.com/Security-Cluster-TU-Eindhoven/znpa-umas
- **RP**: Digital Bond Redpoint, `modicon-info.nse`. Nmap lisansı. https://github.com/digitalbond/Redpoint
- **LIRAS**: "The Unity (UMAS) protocol", bölüm I–V, 2017. http://lirasenlared.blogspot.com/2017/08/the-unity-umas-protocol-part-i.html ve devamı.
- **KASP**: Kaspersky ICS CERT, *The secrets of Schneider Electric's UMAS protocol*, 2022, s.7-13. Yalnız ileti yapısı ve ret davranışı için kullanıldı. https://ics-cert.kaspersky.com/media/Kaspersky-ICS-CERT-The-secrets-of-Schneider-Electrics-UMAS-protocol-En.pdf
- **BH24**: A. Zaltzman ve A. Wool, Black Hat Europe 2024 bildiri metni, 26.11.2024. Yalnız ileti yapısı ve ret kodu için kullanıldı. https://i.blackhat.com/EU-24/Presentations/EU-24-Zaltzman-From-Pass-the-Hash-to-Code-Execution-wp.pdf
- **SIBER**: Schneider Electric, *Modicon Controller Systems Cybersecurity User Guide*, EIO0000001999.11, 11/2023, s.20-22, 99-101, 112. https://media.distributordatasolutions.com/228/schneider_synd_ca/f0b8d1c1bfdcab95d4aac9232d969e5165316f22.pdf
- **FW580**: Schneider Electric, *Modicon M580 Firmware History*, RN0000000110.01, 01/2024, s.11. https://media.province-electric.com/schneider_synd_rework/2024q1/documents/2003e9ea40a53717ca9c96dad180c5534e0ef573.pdf
- **TALOS**: Cisco Talos, Modicon M580 UMAS duyuruları TALOS-2018-0735…0738, TALOS-2019-0763…0770, 0806, 0807, 0866. Yalnız etki ve işlev kodu için kullanıldı. https://talosintelligence.com/vulnerability_reports/TALOS-2018-0738 ve öbürleri
- **M340E**: Schneider Electric, *Modicon M340 for Ethernet*, 31007131.17, 10/2019, s.76, 188, 190, 234, 256, 345. https://media.distributordatasolutions.com/schneider2/2021q1/documents/1cc5ad5b22977f6727e3c49ee62e5bf890f45295.pdf
- **FA241062**: Schneider Electric SSS, M580 yerel ve uzak G/Ç adresleme: https://www.se.com/us/en/faqs/FA241062/
- **FAQ220396**: Schneider Electric SSS FAQ000220396 (M340 Modbus birim numarası), se.com
- **Shadowserver**: Accessible Modbus raporu, örnek satırlar 2022-02-17: https://www.shadowserver.org/hp-rewrite/beb13b3f29740c6f27c875c8205201bb
- Kod adları için ayrıca okundu: yanissec/umas-wireshark-dissector (MIT), kushfj/se-umas (GPL-3.0), biero-el-corridor ve CTM1 çözümleyicileri (lisans belirtilmemiş). Hiçbirinden kod alınmadı.
