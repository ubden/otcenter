# Ağda cihaz arama

Kod: `crates/otc-drivers/src/find`, `crates/otc-server/src/api/discovery.rs`, `web/src/pages/devices/finder`. Kanıt: birim testleri ve `otc-sim` ile denendi, gerçek bir ağda **denenmedi**. SNMP ile üreticilerin tablodaki satırları yalnızca belgeye dayanır.

## Nasıl ilerler

1. **Herkese sorulan iki soru.** Kendi ağlarımızın her birine EtherNet/IP ListIdentity (UDP 44818) ve mDNS (UDP 5353: ESPHome, Shelly, MQTT sunucusu, SLZB-06) gider. İkisi de iki kez sorulur.
2. **Adres başına bir ping.** Ping'e yanıt vermeyen cihaz, aynı ağdaysa ağ kartının adresinden (ARP) anlaşılır. Mac bu listeyi vermez.
3. **Yanıt veren adrese ilk soru.** Protokol seçilmişse yalnızca o protokolün, seçilmemişse ağ kartının üreticisine uyan protokollerin ilk okuma sorusu gönderilir. Üretici bilinmiyorsa kapılar sırayla denenir.
4. **Hâlâ modelini söylemeyen cihaza SNMP.** Tek okuma sorusu: `sysDescr` ve `sysName`. Yalnızca fabrika çıkışındaki `public` adıyla sorulur. Başka ad denenmez, çünkü bu parola denemek olur.

## Sınırlar

| Kural | Nerede |
|---|---|
| Yalnızca biri "Ara" düğmesine basınca başlar, sayfa kapanınca durur | `discovery.rs` `Running` |
| En çok 1024 adres; internet adresleri aranmaz | `range.rs` |
| Aynı anda tek arama, en çok 32 adres; bir cihaza aynı anda tek bağlantı, arada 120 ms | `app.searching`, `Pace`, `Board::turn` |
| Oturum açılmaz, kayıtlı parola gönderilmez | `Driver::greet`, `tests/find/greetings.rs` |
| Yönlendiricinin arkasında, protokol seçilmemişse yalnızca ping'e yanıt veren adrese soru gider. Protokol seçilmişse o protokolün ilk sorusu yanıt vermeyen adrese de gider | `Board::look` |
| Denetim kaydına kim, hangi aralık ve hangi protokol yazılır | `network.search` |

## Marka marka en kolay yol

| Cihaz | Nasıl bulunur | Kullanıcıya kalan |
|---|---|---|
| Rockwell Logix, Omron NJ/NX ve EtherNet/IP kartlı CJ | Tek soruyla hepsi (ListIdentity) | Yok. Denetleyici 0. yuvada değilse yuva numarası |
| Ethernet portlu Delta DVP, AS, AH | ListIdentity, yoksa Modbus 502 | Yanıt modeli söylemezse model |
| Schneider M241, M251, M262 | Kutudan çıktığı hâliyle **yanıt vermez**. Projede EtherNet/IP varsa ListIdentity, Modbus sunucusu açıksa Modbus 43/14 | Machine Expert'te Modbus sunucusunu ya da EtherNet/IP'yi açmak |
| Schneider M580 | Modbus 43/14; yalnızca projedeki "Access Control" listesinde yazan adrese. ListIdentity ancak "Unlock Security" sonrasında | Bu bilgisayarın adresini CPU'nun projesine yazmak |
| Siemens S7-300/400/1200/1500, LOGO! | S7 sorusu, TCP 102. Yuva 2, 3, 1 ve 0 denenir | S7-1200/1500'de web sunucusu kullanıcısı ve parolası; sertifikayı bir kez onaylamak |
| Siemens paneller, SCALANCE | SNMP açıksa model ve sipariş numarası; kapalıysa ağ kartı | SNMP kapalıysa model |
| Schneider M340 | Modbus 43/14 | Yok |
| Schneider M221 | Modbus 43/14 | Machine Expert Basic'te "Modbus server enabled"; kapalı gelir |
| Omron CP, CJ, CS | FINS 0501, UDP 9600 | Yok |
| Mitsubishi | SLMP 0101 | **Port.** GX Works'te bir kez SLMP bağlantısı açmak gerekir |
| LS | FEnet, TCP 2004 | XGI/XGR/XGB için aile |
| FATEK | Port 500, komut 53 (port 111 uzaktan ayar içindir, sorulmaz) | İstasyon numarası 1 değilse numara |
| ABB AC500 | Modbus açıksa oradan, değilse ağ kartı | Model |
| Weintek | TCP 8000 | Model: panel yalnızca bir sayı verir, tablosu yayımlanmamış |
| Delta DOP, GOT, CP600, Omron NB/NA, Magelis | Ağ kartı ile açık FTP ve VNC portları | Model, parola |
| ESPHome, Shelly | Kendini duyurur (mDNS) | Şifreleme anahtarı veya parola, varsa |
| Raspberry Pi ve endüstriyel bilgisayarlar | SSH karşılaması | Kullanıcı ve parola veya anahtar |
| MQTT ile bağlı kartlar | MQTT sunucusu bulunur, kartlar oradan listelenir | Sunucunun hesabı |

## Üreticinin kendi araması neden kullanılmıyor

Delta DIAScreen ve DCISoft (UDP 20006), Weintek Utility Manager (10275), GX Works (UDP 5009, 5561), GOT (UDP 49153), FATEK Ether_Cfg, ABB Panel Builder (UDP 990 ve ötesi) ve Schneider NetManage (UDP 27126) cihazlarını tek sorguyla bulur. Portları üretici yayımlamış, ama **gönderilen baytları hiçbir kaynak göstermiyor**. Tahminle paket gönderilmez. Bunlar için gerçek cihazla, üreticinin programının yanında alınmış bir ağ kaydı gerekir: [saha-testi.md](../saha-testi.md).

PROFINET DCP (TIA Portal'ın araması) IP kullanmaz ve Windows'ta ayrı bir ağ sürücüsü ister. Npcap'ın lisansı OTCenter ile dağıtılmasına izin vermez.

CODESYS V3 ad hizmeti (TCP 11740, UDP 1740; ABB AC500 V3, Schneider M241/M251/M262) tersine mühendislikle bilinir ve örnek bir yanıtı metin olarak bulunamadı. Bir örnek yanıtla doğrulanana kadar gönderilmez. M241, M251 ve M262'de kutudan çıktığı hâliyle açık olan tek yol budur; bu yüzden orada önce cihazda bir şey açmak gerekir.

SNMP birçok cihazda kapalı gelir: Omron NJ/NX, Schneider M2xx ve M580, S7-1500 V3.0'dan ve Unified paneller 12/2024'ten sonra. Yanıt gelmemesi cihazın olmadığı anlamına gelmez.

## Kaynaklar

- EtherNet/IP: [ethernet-ip.md](ethernet-ip.md) bölüm 3.11
- SNMP v1: RFC 1157; Siemens S7-1500 iletişim el kitabı 11/2026 (V3.0'dan sonra kapalı gelir); Schneider M262 kılavuzu EIO0000003651 (`sysName` sipariş numarasıdır)
- mDNS: RFC 6762, RFC 6763; ESPHome ve Shelly belgeleri
- Ağ kartı üreticileri: IEEE kayıtları, npm `oui-data` 2.1.91 (BSD-2-Clause), 2026-12-30
- Port listeleri: Mitsubishi FX5 ve QnUCPU Ethernet el kitapları, GOT3000 kılavuzu, Weintek SSS 34, ABB PB610, Delta DVPEN01-SL, Schneider M241/M262 kılavuzları
