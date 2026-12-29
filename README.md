# OTCenter

Fabrikadaki PLC, HMI ve endüstriyel bilgisayarları tek yerden görmek, yedeklemek ve yönetmek için yerel kurulan açık kaynak yazılım.

*English summary below.*

> **Durum: geliştiriliyor.** Bu depo henüz bir sürüm değil. Bugüne kadar yalnızca kendi simülatörlerimizle denendi, gerçek bir cihazda doğrulanmadı. Üretimdeki makinelerde kullanmayın.

## Ne yapıyor?

| | Durum |
|---|---|
| Cihaz envanteri, bölümler, kat planı üzerinde yerleşim | Çalışıyor |
| Her model için ayrı çizim içeren kütüphane | 227 ürün ailesi, 906 model |
| Canlı sağlık denetimi, olay kaydı | Aşağıdaki sürücülerle |
| Canlı giriş ve çıkışlar (PLC klemensi, ESP ve Raspberry Pi pini) | Aşağıdaki sürücülerle |
| Program geçmişi (git), dışarıdan değişikliği fark etme | Cihazdan ya da proje klasörü izlenerek |
| ESP kartına ağdan program yükleme | Sunucu tarafı hazır, ekranı yapılıyor |
| Hafıza kartı imajı alma ve geri yazma | Çalışıyor, gerçek kartla denenmedi |
| NAS ve bulut kopyaları, Windows kurulumu | Sırada |
| VNC ile ekran izleme ve kontrol | Çalışıyor; panelde VNC açma adımları modele göre gösterilir |

### Sürücüler

| Bağlantı | Sağlık | Canlı G/Ç | Programı alma | Değişikliği fark etme |
|---|---|---|---|---|
| Siemens S7-300/400 | var | var | var | var |
| Siemens S7-1500, S7-1200 G2 (Web API) | var | – | yalnızca CPU STOP'tayken | var |
| Mitsubishi MELSEC (SLMP) | var | var | – | var |
| Omron (FINS) | var | var | var | var |
| FATEK | var | var | – | – |
| LS ELECTRIC (FEnet) | var | var | – | var |
| Rockwell (EtherNet/IP) | var | – | – | ipucu |
| Schneider M340 (UMAS) | erişim | – | – | ipucu |
| Schneider M221 (Modbus TCP) | var | – | – | var |
| Schneider M241, M251, M262 (Modbus TCP) | var | – | – | ipucu |
| Delta DVP ES2, EX2, SS2, SA2, SX2, SE (Modbus TCP) | var | var | – | ipucu |
| Weintek panel (projede MODBUS Server varsa) | var | – | – | ipucu |
| Modbus TCP | erişim | var | – | – |
| ESP kartı (MQTT), ESPHome | var | var | – | var |
| Tasmota | var | var | – | – |
| Shelly | var | var | var | var |
| Raspberry Pi ve Linux (SSH) | var | var | var | var |
| Node-RED | var | – | akışlar | var |

Programı ağdan alınamayan cihazlarda geçmiş, proje dosyası eklenerek veya mühendislik klasörü izlenerek tutulur.

Her yetenek bir kanıt etiketi taşır: *doğrulanmadı*, *belgeli*, *simülatörde denendi* veya *sahada doğrulandı*. Şu anda hiçbir yetenek sahada doğrulanmış değildir.

## Çalıştırma

Gerekenler: [Rust](https://rustup.rs) 1.91 veya üstü, [Node.js](https://nodejs.org) 22 veya üstü, [pnpm](https://pnpm.io).

```
cd web
pnpm install
pnpm build
cd ..
cargo run --release -p otc-server
```

Tarayıcıda <http://127.0.0.1:8470> adresini açın. İlk kurulum dört adımdır; sonunda "Demo fabrika" seçilirse gerçek cihaz olmadan sanal cihazlarla denenebilir.

Veriler `%ProgramData%\OTCenter` altında durur. Başka bir klasör için `--data <klasör>` kullanın. Yönetici parolası unutulduysa: `otcenter reset-password <kullanıcı>`.

### Mühendislik bilgisayarındaki projeleri izleme

Ayarlar > Ağ erişimi açılır, sonra Köprüler altında bilgisayar eklenir. Ekranda çıkan komut o bilgisayarda çalıştırılır:

```
otcenter-bridge pair <kod> --allow "C:\Projeler"
otcenter-bridge run
```

## Güvenlik ilkeleri

- İzleme yalnızca okuma komutları gönderir. Her sürücünün izin listesi vardır, listede olmayan komut ağa çıkamaz.
- Parola veya okuma koruması aşılmaz; sonuç "korumalı" olarak gösterilir.
- Sunucu başta yalnızca kurulduğu bilgisayardan açılır. Yönetici ağ erişimini açarsa bağlantı TLS ile şifrelenir.
- Cihaz parolaları şifreli saklanır, yapılan işlemler zincirlenmiş bir denetim kaydına yazılır.

## Belgeler

- [Mimari](docs/mimari.md)
- [Cihaz kütüphanesi nasıl genişletilir](library/README.md)
- [Araştırma notları](docs/arastirma)

## Lisans

[AGPL-3.0-or-later](LICENSE). Ürün ve marka adları sahiplerine aittir. Çizimler bu proje için hazırlanmıştır, üreticilerle bağlantı veya onay ifade etmez.

---

**English.** OTCenter is a self-hosted, open source program to see, back up and manage the PLCs, HMIs and industrial PCs of a plant from one place. It is under development and has only been tried against its own simulators, never on a real device. The interface is available in Turkish and English. To run it, build `web` with pnpm and start `cargo run --release -p otc-server`, then open <http://127.0.0.1:8470>.
