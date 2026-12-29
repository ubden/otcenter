# Yalnızca okuyan SSH hesabı / A read-only SSH account

[Türkçe](#türkçe) · [English](#english)

## Türkçe

`otcenter-read`, OTCenter'ın bir Raspberry Pi'ye ya da başka bir Linux bilgisayara bağlandığı hesabı sınırlar. Hesap yalnızca listedeki okuma komutlarını çalıştırabilir; komut satırı açamaz, dosya değiştiremez, bilgisayarı yeniden başlatamaz. Sürücü sınırsız bir hesapla da yalnızca okur; bu dosya aynı sınırı cihazın kendisinde de kurar.

### Kurulum

Komutları cihazda, yönetici hesabıyla çalıştırın.

1. SSH'ı açın. Raspberry Pi OS'ta kapalı gelir: `sudo raspi-config`, sonra *Interface Options*, *SSH*.
2. Ayrı bir hesap açın. Parolası olmaz, `sudo` yetkisi verilmez:

   ```sh
   sudo adduser --disabled-password --gecos "" otcenter
   sudo usermod -aG gpio,video otcenter
   ```

   `gpio` pinleri, `video` besleme ve yavaşlatma durumunu okumak içindir. Raspberry Pi olmayan bilgisayarda ikinci satırı atlayın.
3. Dosyayı kurun. Sahibi `root` olmalıdır:

   ```sh
   sudo install -D -o root -g root -m 0755 otcenter-read /usr/local/lib/otcenter/read
   ```

4. Kendi bilgisayarınızda yalnızca bu iş için bir anahtar üretin. Parola sorulduğunda boş bırakın:

   ```sh
   ssh-keygen -t ed25519 -f otcenter-key
   ```

5. Cihazda klasörü oluşturun ve dosyayı açın:

   ```sh
   sudo mkdir -p /home/otcenter/.ssh
   sudo nano /home/otcenter/.ssh/authorized_keys
   ```

   Anahtarın açık yarısını (`otcenter-key.pub`), başına sınırları ekleyerek **tek satır** olarak yazın. `<sunucu adresi>` yerine OTCenter sunucusunun IP adresi gelir:

   ```
   restrict,from="<sunucu adresi>",command="/usr/local/lib/otcenter/read" ssh-ed25519 AAAA...
   ```

   Dosya da `root`'a ait olsun; yoksa hesap kendi sınırını kaldırabilir:

   ```sh
   sudo chown -R root:otcenter /home/otcenter/.ssh
   sudo chmod 750 /home/otcenter/.ssh
   sudo chmod 640 /home/otcenter/.ssh/authorized_keys
   sudo chown root:root /home/otcenter
   sudo chmod 755 /home/otcenter
   ```

6. Cihazın kendi anahtarını okuyun ve bir yere yazın:

   ```sh
   ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub
   ```

7. OTCenter'da cihazı ekleyin: protokol *Raspberry Pi / Linux (SSH)*, kullanıcı `otcenter`, parola alanına `otcenter-key` dosyasının tamamı, *Bilgisayarın anahtarı* alanına 6. adımdaki `SHA256:...` değeri. Ardından `otcenter-key` dosyasını bilgisayarınızdan silin.

### Bilinmesi gerekenler

- Hesap yalnızca kendi okuyabildiği dosyaları yedekler. Yalnızca `root`'un okuyabildikleri yedekte "bu hesapla okunamıyor" diye listelenir. Bu bilinçli bir seçimdir; hesabı `root` yapmayın.
- Program klasörünüz `/home` altındaysa hesabın okuma hakkı olmalı. Örnek: `sudo setfacl -m u:otcenter:x /home/pi` ve `sudo setfacl -R -m u:otcenter:rX /home/pi/program`. Komut yoksa önce `sudo apt install acl`.
- Parola ve anahtar içeren dosyalar adından ve içeriğinden tanınır; alınmaz, yalnızca adları listelenir. Alışılmadık biçimde yazılmış bir parola gözden kaçabilir.
- OTCenter güncellendiğinde "script has another version" hatası çıkarsa bu klasördeki yeni dosyayı 3. adımdaki gibi yeniden kurun.
- Kurulum gerçek bir cihazda henüz denenmedi.

### Deneme

```sh
ssh -i otcenter-key otcenter@<cihaz> "uname -s"             # otcenter-read 1
ssh -i otcenter-key otcenter@<cihaz> "pinctrl set 17 op"    # otcenter-read: not on the list
```

## English

`otcenter-read` limits the account with which OTCenter signs in to a Raspberry Pi or another Linux computer. The account can run the reading commands on the list and nothing else: no shell, no changed files, no restart. The driver only reads with an unlimited account as well; this file sets the same limit on the device itself.

### Installation

Run the commands on the device with an administrator's account.

1. Switch SSH on. It is off in Raspberry Pi OS: `sudo raspi-config`, then *Interface Options*, *SSH*.
2. Create an account of its own, without a password and without `sudo`:

   ```sh
   sudo adduser --disabled-password --gecos "" otcenter
   sudo usermod -aG gpio,video otcenter
   ```

   `gpio` is for reading the pins, `video` for the state of supply and throttling. Leave out the second line on a computer that is no Raspberry Pi.
3. Install the file. It has to belong to `root`:

   ```sh
   sudo install -D -o root -g root -m 0755 otcenter-read /usr/local/lib/otcenter/read
   ```

4. Make a key for this purpose alone on your own computer. Leave the passphrase empty:

   ```sh
   ssh-keygen -t ed25519 -f otcenter-key
   ```

5. Create the folder on the device and open the file:

   ```sh
   sudo mkdir -p /home/otcenter/.ssh
   sudo nano /home/otcenter/.ssh/authorized_keys
   ```

   Write the public half (`otcenter-key.pub`) into it, with the limits in front, as **one line**. `<server address>` is the IP address of the OTCenter server:

   ```
   restrict,from="<server address>",command="/usr/local/lib/otcenter/read" ssh-ed25519 AAAA...
   ```

   Let this file belong to `root` too, or the account could lift its own limits:

   ```sh
   sudo chown -R root:otcenter /home/otcenter/.ssh
   sudo chmod 750 /home/otcenter/.ssh
   sudo chmod 640 /home/otcenter/.ssh/authorized_keys
   sudo chown root:root /home/otcenter
   sudo chmod 755 /home/otcenter
   ```

6. Read the device's own key and write it down:

   ```sh
   ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub
   ```

7. Add the device in OTCenter: protocol *Raspberry Pi / Linux (SSH)*, user `otcenter`, the whole file `otcenter-key` in the password field, the value `SHA256:...` from step 6 as *Host key*. Then delete `otcenter-key` from your computer.

### Good to know

- The account backs up only what it may read. What only `root` may read is listed in the backup as "cannot be read with this account". That is on purpose; do not turn the account into `root`.
- If your program lives below `/home`, the account needs the right to read it, for example `sudo setfacl -m u:otcenter:x /home/pi` and `sudo setfacl -R -m u:otcenter:rX /home/pi/program`. If the command is missing, first `sudo apt install acl`.
- Files that hold passwords or keys are recognised by name and content and left out; only their names are listed. A password written in an unusual way can be missed.
- If an update of OTCenter reports "script has another version", install the new file from this folder again as in step 3.
- The installation has not been tried on a real device yet.

### Trying it

```sh
ssh -i otcenter-key otcenter@<device> "uname -s"             # otcenter-read 1
ssh -i otcenter-key otcenter@<device> "pinctrl set 17 op"    # otcenter-read: not on the list
```
