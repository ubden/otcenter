//! What a backup leaves out, judged by name before a file is read and by content after.
//! A backup goes into git, where a password would stay for good; in doubt a file is left
//! out and named, so that a person can decide.

/// Why something is not in the backup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Left {
    Secret,
    /// Comes with a package or the firmware and returns with it.
    FromPackages,
    /// Libraries and histories that the tools of a programmer bring back.
    Rebuilt,
    /// Records, caches and databases in use: never twice the same.
    Changing,
    TooLarge,
    NoRight,
    Unreadable,
}

impl Left {
    pub const ALL: [Self; 7] = [
        Self::Secret,
        Self::FromPackages,
        Self::Rebuilt,
        Self::Changing,
        Self::TooLarge,
        Self::NoRight,
        Self::Unreadable,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Secret => "secret",
            Self::FromPackages => "from_packages",
            Self::Rebuilt => "rebuilt",
            Self::Changing => "changing",
            Self::TooLarge => "too_large",
            Self::NoRight => "no_right",
            Self::Unreadable => "unreadable",
        }
    }
}

/// Files and folders whose very purpose is a secret, by their full name.
const SECRET_NAMES: &[&str] = &[
    ".aws",
    ".azure",
    ".bash_history",
    ".docker",
    ".env",
    ".git-credentials",
    ".gnupg",
    ".kube",
    ".lesshst",
    ".mozilla",
    ".my.cnf",
    ".netrc",
    ".node_repl_history",
    ".npmrc",
    ".password-store",
    ".pgpass",
    ".pypirc",
    ".python_history",
    ".sqlite_history",
    ".ssh",
    ".viminfo",
    ".vnc",
    ".zsh_history",
    "chap-secrets",
    "chromium",
    "custom.toml",
    "firstrun.sh",
    "google-chrome",
    "gshadow",
    "gshadow-",
    "machine-id",
    "network-config",
    "opasswd",
    "openvpn",
    "pap-secrets",
    "passwd.client",
    "rclone",
    "sasl_passwd",
    "secrets.yaml",
    "secrets.yml",
    "security.key",
    "shadow",
    "shadow-",
    "system-connections",
    "user-data",
    "userconf",
    "userconf.txt",
    "wireguard",
    "wpa_supplicant",
];

const SECRET_ENDINGS: &[&str] = &[
    ".jks",
    ".kdbx",
    ".key",
    ".keys",
    ".keystore",
    ".keytab",
    ".p12",
    ".pfx",
    ".ppk",
    ".psk",
];

/// Parts of a name that give away what a file holds.
const SECRET_PARTS: &[&str] = &[
    "credential",
    "parola",
    "password",
    "secret",
    "sifre",
    "Şifre",
    "Şİfre",
    "şifre",
];

pub fn is_secret_name(path: &str) -> bool {
    let name = last(path).to_ascii_lowercase();
    let stem = name
        .rsplit_once('.')
        .map_or(name.as_str(), |(stem, _)| stem);
    let is_pam = path.starts_with("/etc/pam.d/");
    let in_folder = |folder: &str| path.contains(&format!("/{folder}/"));
    SECRET_NAMES.contains(&name.as_str())
        || SECRET_ENDINGS.iter().any(|e| name.ends_with(e))
        || (SECRET_PARTS.iter().any(|p| name.contains(p)) && !is_pam)
        || (name.ends_with("passwd") && !is_pam && path != "/etc/passwd")
        || (["token", "tokens"].iter().any(|t| name.ends_with(t) || stem.ends_with(t))
            && !is_source(path))
        // Those of apt are public and belong to the list of its sources.
        || (name == "keyrings" && !path.starts_with("/etc/apt/"))
        || name.starts_with(".env.")
        || (["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"]
            .iter()
            .any(|kind| name.starts_with(kind))
            && !name.ends_with(".pub"))
        || (name.starts_with("ssh_host_") && !name.ends_with(".pub"))
        || (name.starts_with("wpa_supplicant") && name.ends_with(".conf"))
        // Node-RED keeps the key of its credentials here.
        || name.ends_with("_cred.json")
        || name.starts_with(".config.runtime.json")
        || (in_folder("etc/ssl") && name == "private")
        || (path.starts_with("/etc/netplan/") && name.ends_with(".yaml"))
        || (path.starts_with("/etc/apt/") && name.starts_with("auth.conf"))
        || (path.starts_with("/etc/mosquitto/") && name == "pwfile")
        || (path.starts_with("/etc/cups/") && name.starts_with("printers.conf"))
}

/// Left out by name for another reason than a secret.
pub fn other_reason(path: &str, boot: &str) -> Option<Left> {
    let name = last(path);
    let lower = name.to_ascii_lowercase();
    let starts = |list: &[&str]| list.iter().any(|s| lower.starts_with(s));
    let ends = |list: &[&str]| list.iter().any(|s| lower.ends_with(s));
    let in_boot = path.strip_prefix(boot).is_some_and(|r| r.starts_with('/'));
    if in_boot
        && (starts(&[
            "bootcode",
            "config-",
            "fixup",
            "initramfs",
            "initrd",
            "kernel",
            "start",
            "system.map",
            "vmlinuz",
        ]) || ends(&[".dtb", ".efi", ".elf", ".mod"])
            || matches!(
                lower.as_str(),
                "license.oracle" | "copying.linux" | "firmware"
            ))
    {
        return Some(Left::FromPackages);
    }
    if name == "__pycache__" || ends(&[".pyc"]) {
        return Some(Left::FromPackages);
    }
    if matches!(
        name,
        ".git" | ".venv" | "venv" | "node_modules" | "dist-packages" | "site-packages"
    ) {
        return Some(Left::Rebuilt);
    }
    let changing = matches!(name, ".cache" | ".updated" | ".pwd.lock" | "lost+found")
        || matches!(
            path,
            "/etc/adjtime"
                | "/etc/fake-hwclock.data"
                | "/etc/ld.so.cache"
                | "/etc/mtab"
                | "/etc/resolv.conf"
                | "/etc/udev/hwdb.bin"
        )
        || (path.starts_with("/etc/cups/") && starts(&["subscriptions.conf"]))
        || ends(&[
            ".db",
            ".db-journal",
            ".db-shm",
            ".db-wal",
            ".db3",
            ".log",
            ".pid",
            ".sqlite",
            ".sqlite-journal",
            ".sqlite-shm",
            ".sqlite-wal",
            ".sqlite3",
            ".swp",
            ".tmp",
        ])
        || lower.contains(".log.");
    changing.then_some(Left::Changing)
}

fn last(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Words that name a secret when a value follows them. Only ASCII letters are made small
/// before the comparison.
const KEYS: &[&str] = &[
    "access_key",
    "accesskey",
    "api-key",
    "api_key",
    "apikey",
    "auth_key",
    "authkey",
    "authtok",
    "bindpw",
    "encryption_key",
    "encryptionkey",
    "parola",
    "passphrase",
    "passwd",
    "password",
    "private_key",
    "privatekey",
    "psk",
    "pwd",
    "requirepass",
    "secret",
    "secret_key",
    "secretkey",
    "shared_key",
    "sharedkey",
    "sifre",
    "token",
    "wep_key",
    "wireless-key",
    "Şİfre",
    "Şifre",
    "şifre",
];

/// Functions that take a user and a password in this order.
const CALLS: &[&str] = &[
    ".login(",
    "auth=(",
    "httpbasicauth(",
    "username_pw_set(",
    "wifi.begin(",
];

/// Programs whose short option takes a password.
const PROGRAMS: &[(&str, &str)] = &[("mosquitto_", "-P"), ("sshpass", "-p")];

/// So much of a line is looked at behind a word. A line of megabytes would otherwise be
/// read again from each word in it.
const MAX_VALUE: usize = 256;

const KEY_MARKS: &[&str] = &[
    "PRIVATE KEY-----",
    "PRIVATE KEY BLOCK-----",
    "OpenVPN Static key",
    "PuTTY-User-Key-File",
];

/// Whether the text holds a key, the hash of a password or a password as a value.
pub fn holds_secret(path: &str, bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    if KEY_MARKS.iter().any(|m| text.contains(m)) || holds_hash(&text) {
        return true;
    }
    let is_program = bytes.contains(&0);
    // They name the words in settings and lists of their own, without a value of ours.
    let harmless = matches!(
        path,
        "/etc/nsswitch.conf" | "/etc/services" | "/etc/ssl/openssl.cnf"
    ) || path.starts_with("/etc/pam.d/");
    if is_program || harmless {
        return false;
    }
    let source = is_source(path);
    // Only a shell takes a text without quotes for a value.
    let bare = !source || path.ends_with(".sh") || path.ends_with(".bash");
    // Examples in the comments of a package are no secrets; notes of our own may be.
    let packaged = path.starts_with("/etc/") || path.starts_with("/boot/");
    text.lines().any(|line| {
        let start = line.trim_start();
        // In other files two strokes begin a network address, as in fstab.
        let comment = start.starts_with(['#', ';']) || (source && start.starts_with("//"));
        !(comment && packaged) && (holds_login(line) || holds_value(line, bare))
    })
}

pub fn is_source(path: &str) -> bool {
    let name = last(path).to_ascii_lowercase();
    let ending = name.rsplit_once('.').map_or("", |(_, e)| e);
    matches!(
        ending,
        "bash"
            | "c"
            | "cc"
            | "cpp"
            | "cs"
            | "go"
            | "h"
            | "hpp"
            | "ino"
            | "java"
            | "js"
            | "lua"
            | "mjs"
            | "php"
            | "pl"
            | "py"
            | "rb"
            | "rs"
            | "sh"
            | "st"
            | "ts"
    )
}

/// `$6$salt$hash` and its relatives, as `crypt` writes them.
fn holds_hash(text: &str) -> bool {
    const KINDS: &[&str] = &[
        "$1$", "$5$", "$6$", "$7$", "$y$", "$2a$", "$2b$", "$2y$", "$apr1$", "$argon2", "$pbkdf2",
        "$scrypt$",
    ];
    KINDS.iter().any(|kind| {
        text.match_indices(kind).any(|(at, _)| {
            let rest = &text.as_bytes()[at + kind.len()..];
            let part_of_hash = |b: &&u8| {
                b.is_ascii_alphanumeric() || matches!(b, b'.' | b'/' | b'$' | b'=' | b'+')
            };
            rest.iter().take(24).take_while(part_of_hash).count() >= 20
        })
    })
}

/// `scheme://user:password@host`
fn holds_login(line: &str) -> bool {
    line.match_indices("://").any(|(at, mark)| {
        let rest = &line[at + mark.len()..];
        let end = rest.find(|c: char| c.is_whitespace() || "/\"'<>`".contains(c));
        let place = &rest[..end.unwrap_or(rest.len())];
        place
            .rsplit_once('@')
            .and_then(|(login, _)| login.split_once(':'))
            .is_some_and(|(_, password)| is_literal(password, 1))
    })
}

fn holds_value(line: &str, bare: bool) -> bool {
    // ASCII only, so that places in both texts stay the same.
    let lower = line.to_ascii_lowercase();
    let is_value = |at: usize| value_after(window(&line[at..]), bare).is_some_and(is_secret);
    let named = |key: &&str| {
        let mut places = lower.match_indices(*key);
        places.any(|(at, _)| is_value(at + key.len()))
    };
    let mut short = lower.match_indices("pass").filter(|(at, _)| {
        let before = &lower[..*at];
        !["by", "com", "sur", "tres"]
            .iter()
            .any(|w| before.ends_with(w))
    });
    KEYS.iter().any(named)
        || short.any(|(at, word)| is_value(at + word.len()))
        || holds_account(line, &lower)
        || holds_word_pair(line, bare)
}

fn window(rest: &str) -> &str {
    &rest[..rest.floor_char_boundary(MAX_VALUE)]
}

/// The value in `= value`, `: "value"`, `"] = 'value'`, ` "value"`, `>value<` and the like.
/// Without `bare` only what stands in quotes is one.
fn value_after(rest: &str, bare: bool) -> Option<&str> {
    // `#define PASSWORD "value"`
    if rest.starts_with([' ', '\t'])
        && let Some(value) = quoted(rest.trim_start())
    {
        return Some(value);
    }
    // `password2`, `password_2`, `password[]`, and quotes of a text within a text.
    let numbered = rest
        .strip_prefix('_')
        .filter(|r| r.starts_with(|c: char| c.is_ascii_digit()));
    let rest = numbered
        .unwrap_or(rest)
        .trim_start_matches(|c: char| c.is_ascii_digit() || "\"'\\[])".contains(c))
        .trim_start();
    // `<password>value</password>` and `name="password" value="value"`
    if bare && let Some(inner) = rest.strip_prefix('>') {
        return inner.split('<').next().map(str::trim);
    }
    if let Some(value) = rest.strip_prefix("value=") {
        return quoted(value);
    }
    let rest = rest.strip_prefix(":=").or_else(|| {
        let rest = rest.strip_prefix(['=', ':'])?;
        // A comparison and a path of names give nothing away.
        (!rest.starts_with(['=', ':'])).then_some(rest)
    })?;
    let rest = rest.trim_start();
    if let Some(value) = quoted(rest) {
        return Some(value);
    }
    let end = rest.find(|c: char| c.is_whitespace() || ",;)}".contains(c));
    let (word, after) = rest.split_at(end.unwrap_or(rest.len()));
    // `password: str = "value"`
    let typed = after.trim_start().strip_prefix('=').map(str::trim_start);
    typed.and_then(quoted).or(bare.then_some(word))
}

fn quoted(text: &str) -> Option<&str> {
    let text = text.trim_start_matches('\\');
    let mark = text.chars().next().filter(|c| "\"'`".contains(*c))?;
    text[1..].split(mark).next()
}

/// `username_pw_set("user", "password")` and `mosquitto_pub -P password`
fn holds_account(line: &str, lower: &str) -> bool {
    let in_call = CALLS.iter().any(|call| {
        lower.match_indices(call).any(|(at, _)| {
            let given = window(&line[at + call.len()..]).split_once(',');
            given
                .and_then(|(_, second)| quoted(second.trim_start()))
                .is_some_and(is_secret)
        })
    });
    in_call
        || PROGRAMS.iter().any(|(program, option)| {
            let Some(at) = lower.find(program) else {
                return false;
            };
            let mut words = line[at..].split_whitespace();
            words.any(|w| w == *option) && words.next().is_some_and(is_secret_word)
        })
}

/// `wpa-psk value` as a line of its own and `--password value` anywhere.
fn holds_word_pair(line: &str, bare: bool) -> bool {
    if !bare {
        return false;
    }
    let names_secret = |word: &str| {
        let word = word.to_ascii_lowercase();
        !word.contains('/') && KEYS.iter().any(|key| word.ends_with(key))
    };
    let mut words = line.split_whitespace();
    if let (Some(name), Some(value), None) = (words.next(), words.next(), words.next())
        && names_secret(name)
        && is_secret_word(value)
    {
        return true;
    }
    let mut words = line.split_whitespace().peekable();
    while let Some(word) = words.next() {
        if word.starts_with("--")
            && names_secret(word)
            && words.peek().is_some_and(|value| is_secret_word(value))
        {
            return true;
        }
    }
    false
}

fn is_secret(value: &str) -> bool {
    is_literal(value, 4)
}

/// The same for a word that may still have its quotes.
fn is_secret_word(word: &str) -> bool {
    !word.starts_with('-') && is_secret(word.trim_matches(['"', '\'']))
}

/// Not a variable, a placeholder, a file or a switch.
fn is_literal(value: &str, least: usize) -> bool {
    let lower = value.to_ascii_lowercase();
    let is_name = |t: &str| t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let stands_in = match value.chars().next() {
        Some('$') => value[1..].starts_with(['{', '(']) || is_name(&value[1..]),
        Some('%') => value.len() <= 3 || value[1..].starts_with(['(', '{']) || value.ends_with('%'),
        Some('*') => value.chars().all(|c| c == '*'),
        // Reference to another file in the settings of home automation.
        Some('!') => lower.starts_with("!secret") || lower.starts_with("!env"),
        Some(first) => "{<[(/".contains(first),
        None => true,
    };
    !stands_in
        && value.chars().count() >= least
        && !matches!(
            lower.as_str(),
            "none"
                | "null"
                | "true"
                | "false"
                | "undefined"
                | "required"
                | "optional"
                | "files"
                | "default"
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_secrets() {
        for path in [
            "/etc/shadow",
            "/etc/shadow-",
            "/etc/gshadow",
            "/etc/ssh/ssh_host_ed25519_key",
            "/etc/NetworkManager/system-connections",
            "/etc/wpa_supplicant/wpa_supplicant-wlan0.conf",
            "/etc/wpa_supplicant",
            "/etc/netplan/50-cloud-init.yaml",
            "/etc/wireguard",
            "/etc/ssl/private",
            "/etc/apt/auth.conf.d",
            "/etc/mosquitto/passwd",
            "/etc/machine-id",
            "/boot/firmware/userconf.txt",
            "/boot/firmware/user-data",
            "/home/pi/.ssh",
            "/home/pi/line/.env",
            "/home/pi/line/.env.local",
            "/home/pi/line/server.key",
            "/home/pi/line/id_ed25519",
            "/home/pi/.node-red/flows_cred.json",
            "/home/pi/.node-red/.config.runtime.json",
            "/opt/line/Credentials.xml",
            "/home/pi/.vnc",
            "/etc/vnc/passwd",
            "/home/pi/line/token.txt",
            "/home/pi/line/.api_token",
            "/home/pi/line/şifreler.txt",
            "/home/pi/line/ŞİFRE.txt",
            "/home/pi/line/parola.ini",
            "/etc/chrony/chrony.keys",
            "/home/pi/.local/share/keyrings",
        ] {
            assert!(is_secret_name(path), "{path}");
        }
        for path in [
            "/etc/passwd",
            "/etc/pam.d/common-password",
            "/etc/ssh/sshd_config",
            "/etc/ssh/ssh_host_ed25519_key.pub",
            "/etc/hosts",
            "/boot/firmware/config.txt",
            "/home/pi/line/main.py",
            "/home/pi/.node-red/flows.json",
            "/etc/pam.d/passwd",
            // Public keys, without which no package can be installed again.
            "/etc/apt/keyrings",
            "/home/pi/line/id_reader.py",
            "/home/pi/line/tokenizer.py",
        ] {
            assert!(!is_secret_name(path), "{path}");
        }
    }

    #[test]
    fn packages_and_records_are_left_out_for_their_reason() {
        let of = |path| other_reason(path, "/boot/firmware");
        for path in [
            "/boot/firmware/kernel8.img",
            "/boot/firmware/start4.elf",
            "/boot/firmware/bcm2711-rpi-4-b.dtb",
            "/home/pi/line/x.pyc",
        ] {
            assert_eq!(of(path), Some(Left::FromPackages), "{path}");
        }
        for path in ["/home/pi/line/node_modules", "/home/pi/line/.git"] {
            assert_eq!(of(path), Some(Left::Rebuilt), "{path}");
        }
        for path in [
            "/etc/fake-hwclock.data",
            "/home/pi/line/run.log",
            "/home/pi/line/run.log.3",
            "/home/pi/line/data.sqlite3",
        ] {
            assert_eq!(of(path), Some(Left::Changing), "{path}");
        }
        for path in [
            "/boot/firmware/config.txt",
            "/boot/firmware/cmdline.txt",
            "/boot/firmware/overlays",
            "/etc/kernel",
            "/etc/logrotate.conf",
            "/home/pi/line/start.sh",
        ] {
            assert_eq!(of(path), None, "{path}");
        }
    }

    #[test]
    fn values_that_give_a_secret_away() {
        for (path, text) in [
            ("/etc/x.conf", "password = hunter22"),
            ("/etc/x.conf", "  db_password: hunter22"),
            ("/etc/x.json", r#"{"mqtt": {"password": "hunter22"}}"#),
            (
                "/etc/fstab",
                "//nas/x /mnt cifs username=u,password=hunter22,ro 0 0",
            ),
            ("/etc/x.env", "export API_KEY='a1b2c3d4'"),
            ("/etc/x.conf", "url = mqtt://line:hunter22@broker:1883"),
            ("/etc/x", "root:$6$abcdefgh$0123456789abcdefghij.klm:19000:"),
            ("/etc/x.js", r#"password: "$2b$08$abcdefghijklmnopqrstuv""#),
            ("/etc/x.pem", "-----BEGIN RSA PRIVATE KEY-----\nMII"),
            ("/home/pi/a.py", "MQTT_PASSWORD = \"hunter22\""),
            ("/home/pi/a.py", "conf['token'] = 'abcd1234'"),
            ("/home/pi/a.py", "# password = 'hunter22'"),
            ("/home/pi/a.go", "token := \"abcd1234\""),
            ("/home/pi/ş.txt", "Şifre notu İ password: çokgizli"),
            // Without a sign between word and value.
            ("/etc/network/interfaces", "    wpa-psk hunter22"),
            ("/etc/mosquitto/conf.d/x.conf", "remote_password hunter22"),
            ("/etc/x.conf", "requirepass hunter22"),
            ("/etc/x.service", "ExecStart=/opt/x --password hunter22 -v"),
            ("/home/pi/a.ino", "#define WIFI_PASSWORD \"hunter22\""),
            ("/home/pi/a.sql", "CREATE USER line PASSWORD 'hunter22';"),
            // Other words and other languages.
            ("/home/pi/a.py", "MQTT_PASS = \"hunter22\""),
            ("/home/pi/a.js", "mqttPass: 'hunter22',"),
            ("/home/pi/a.py", "SECRET_KEY = 'hunter22'"),
            ("/home/pi/a.py", "sifre = \"hunter22\""),
            ("/home/pi/a.py", "MQTT_ŞİFRE = \"hunter22\""),
            ("/home/pi/x.ini", "parola=hunter22"),
            // Other forms of a value.
            ("/home/pi/a.sh", "PASSWORD=hunter22"),
            ("/home/pi/a.py", "password: str = \"hunter22\""),
            ("/home/pi/a.py", "password1 = \"hunter22\""),
            ("/home/pi/a.py", "password_2 = \"hunter22\""),
            ("/home/pi/a.py", "password = \"$ecr!t22\""),
            ("/home/pi/a.cpp", "const char password[] = \"hunter22\";"),
            (
                "/home/pi/flows.json",
                r#"{"func": "x = {\"password\": \"hunter22\"}"}"#,
            ),
            ("/opt/x/app.config", "<Password>hunter22</Password>"),
            (
                "/opt/x/app.config",
                r#"<add key="Password" value="hunter22"/>"#,
            ),
            // Accounts in a call.
            ("/home/pi/a.py", "c.username_pw_set(\"line\", \"hunter22\")"),
            ("/home/pi/a.ino", "WiFi.begin(\"hall\", \"hunter22\");"),
            (
                "/home/pi/a.sh",
                "mosquitto_pub -h broker -u line -P hunter22 -t x",
            ),
        ] {
            assert!(holds_secret(path, text.as_bytes()), "{text}");
        }
    }

    #[test]
    fn mentions_of_a_secret_are_none() {
        for (path, text) in [
            ("/etc/ssh/sshd_config", "PasswordAuthentication yes"),
            ("/etc/nsswitch.conf", "passwd:         files systemd"),
            (
                "/etc/pam.d/common-password",
                "password [success=1 default=ignore] pam_unix.so",
            ),
            ("/etc/x.conf", "#password = hunter22"),
            ("/etc/x.conf", "password_file = /etc/x/pw"),
            ("/etc/x.conf", "password_file /etc/x/pw"),
            ("/etc/x.conf", "password = ${LINE_PASSWORD}"),
            ("/etc/x.conf", "password ="),
            ("/etc/passwd", "pi:x:1000:1000:,,,:/home/pi:/bin/bash"),
            ("/etc/x.conf", "url = https://example.com/a?b=c@d"),
            ("/home/pi/a.py", "password = os.environ['LINE_PASSWORD']"),
            ("/home/pi/a.py", "if token == other: pass"),
            ("/home/pi/a.py", "tokens = split(text)"),
            ("/home/pi/a.sh", "awk '{print \"$1$2\"}'"),
            ("/home/pi/a.sh", "password=\"$1\"; token=$(cat x)"),
            ("/home/pi/a.sh", "mosquitto_pub -u line -P \"$PW\" -t x"),
            ("/home/pi/a.py", "c.username_pw_set(USER, SECRET)"),
            ("/home/pi/a.py", "def connect(user: str, password: str):"),
            ("/home/pi/a.py", "bypass = \"valve\""),
            ("/home/pi/a.ino", "WiFi.begin(ssid, password);"),
            ("/home/pi/a.yaml", "password: !secret mqtt_password"),
            ("/home/pi/a.html", "<label>Password</label>"),
            ("/home/pi/a.html", "<input type=\"password\" name=\"x\">"),
            ("/etc/services", "kpasswd\t\t464/tcp"),
            ("/etc/nginx/x", "proxy_pass http://127.0.0.1:1880;"),
            ("/etc/apparmor.d/x", "  /usr/bin/passwd mrix,"),
            ("/etc/pam.d/x", "password   requisite   pam_deny.so"),
            ("/etc/login.defs", "PASS_MAX_DAYS\t99999"),
        ] {
            assert!(!holds_secret(path, text.as_bytes()), "{text}");
        }
    }

    /// A file from a device must not keep the server busy for hours.
    #[test]
    fn a_line_full_of_words_is_judged_in_time() {
        let begun = std::time::Instant::now();
        for (path, part) in [
            ("/home/pi/a.py", "token="),
            ("/home/pi/a.txt", "token=$token"),
            ("/home/pi/a.py", ".login("),
            ("/home/pi/a.txt", "--token "),
        ] {
            holds_secret(path, part.repeat(40_000).as_bytes());
        }
        assert!(begun.elapsed() < std::time::Duration::from_secs(5));
    }
}
