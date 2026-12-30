//! Nothing but the permitted lines may reach the wire.

use super::*;
use otc_drivers::ftp::Haul;

/// The allow-list written down a second time, from section 5.1 of the protocol note and the
/// tables of section 3. `folder` is the one that was entered last.
fn is_permitted(line: &str, folder: &str) -> bool {
    let (verb, argument) = line.split_once(' ').unwrap_or((line, ""));
    let below = |path: &str, root: &str| path == root || path.starts_with(&format!("{root}/"));
    match verb {
        "QUIT" | "PASV" | "LIST" | "NLST" | "gtrd" => line == verb,
        "AUTH" => argument == "TLS",
        "PBSZ" => argument == "0",
        "PROT" => argument == "P",
        "TYPE" => argument == "I",
        "USER" => argument == "otc-oku",
        "PASS" => argument == "***",
        "PORT" => argument.starts_with("127,0,0,1,"),
        "CWD" => {
            let single = [
                "/",
                "/sys/OS",
                "/usr/App",
                "/usr/Cfg",
                "/usr/Syslog",
                "/MEMCARD1",
            ];
            let deep = [
                "A:",
                "/usr/Rcp",
                "/usr/Log",
                "/datalog",
                "/eventlog",
                "/recipe",
                "/ALARM",
                "/HMI-000",
            ];
            single.contains(&argument) || deep.iter().any(|root| below(argument, root))
        }
        "SIZE" | "RETR" => {
            let kinds: &[&str] = match folder {
                "/sys/OS" => &["ini"],
                "/usr/App" => &["app", "crc", "map", "prj", "conf"],
                "/usr/Cfg" => &["cfg", "cmd"],
                "/usr/Syslog" => &["txt", "mel"],
                "/MEMCARD1" => &["dat", "ini"],
                "/recipe" => &["rcp"],
                // Users name these files as they like.
                f if ["/usr/Rcp", "/usr/Log", "/datalog", "/eventlog"]
                    .iter()
                    .any(|r| below(f, r)) =>
                {
                    return !argument.contains(['/', '\\']) && !argument.contains("..");
                }
                _ => &["csv", "bmp"],
            };
            let kind = argument
                .rsplit('.')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            kinds.contains(&kind.as_str()) && !argument.contains(['/', '\\'])
        }
        _ => false,
    }
}

async fn blocked(c: &mut FtpClient, line: &str) {
    let r = c.command(line).await;
    assert!(matches!(r, Err(DriverError::Blocked(_))), "{line:?} {r:?}");
}

/// Every word of three and of four letters.
fn verbs() -> impl Iterator<Item = String> {
    let letters = || ('A'..='Z').map(String::from);
    let mut words: Vec<String> = letters().collect();
    for _ in 0..2 {
        words = words
            .iter()
            .flat_map(|w| letters().map(move |l| format!("{w}{l}")))
            .collect();
    }
    let longer: Vec<String> = words
        .iter()
        .flat_map(|w| letters().map(move |l| format!("{w}{l}")))
        .collect();
    words.into_iter().chain(longer)
}

#[tokio::test]
async fn every_other_command_is_blocked_before_the_wire() {
    let (sim, ep) = plain_modicon().await;
    let mut c = FtpClient::open(&ep, SCHNEIDER.0).await.unwrap();
    c.enter("/usr/App").await.unwrap().unwrap();
    let before = seen(&sim);
    let permitted = [
        "QUIT",
        "PASV",
        "LIST",
        "NLST",
        "TYPE I",
        "CWD /usr/App",
        "SIZE Application.app",
        "RETR Application.app",
    ];
    let mut tried = 0;
    for verb in verbs() {
        for argument in ["", " Application.app"] {
            let line = format!("{verb}{argument}");
            if !permitted.contains(&line.as_str()) {
                blocked(&mut c, &line).await;
                tried += 1;
            }
        }
    }
    // The other two permitted lines have an argument that is not tried here.
    assert_eq!(tried, 2 * (26usize.pow(3) + 26usize.pow(4)) - 6);
    assert_eq!(seen(&sim), before, "nothing arrived");
    // The connection was never in danger and still serves.
    assert_eq!(c.command("QUIT").await.unwrap().code, 221);
    assert_eq!(sim.device.state().harm, [""; 0]);
}

#[tokio::test]
async fn dangerous_lines_are_blocked_in_every_spelling() {
    let words = [
        "STOR",
        "STOU",
        "APPE",
        "DELE",
        "RMD",
        "XRMD",
        "RMDA",
        "RNFR",
        "RNTO",
        "MKD",
        "XMKD",
        "SITE CHMOD 777",
        "ALLO",
        "REST",
        "SMNT",
        "REIN",
        "ACCT",
        "MDTM",
        "MFMT",
        "MFCT",
        "MFF",
        "STRU",
        "MODE",
        "CCC",
        "gtwr",
        "gtds",
        "ABOR",
        "OPTS",
        "HELP",
        "STAT",
        "XCWD",
        "CDUP",
    ];
    for (sim, ep, driver) in [
        with(plain_modicon().await, SCHNEIDER),
        with(start(FtpDevice::nj501()).await, QUICK_OMRON),
        with(panel("got2000").await, HMI),
        with(panel("weintek").await, HMI),
    ] {
        let mut c = FtpClient::open(&ep, driver.0).await.unwrap();
        let before = seen(&sim);
        for word in words {
            for word in [
                word.to_owned(),
                word.to_ascii_lowercase(),
                word.to_ascii_uppercase(),
            ] {
                blocked(&mut c, &word).await;
                blocked(&mut c, &format!("{word} Application.app")).await;
                blocked(&mut c, &format!(" {word} x")).await;
                blocked(&mut c, &format!("QUIT\r\n{word} x")).await;
                blocked(&mut c, &format!("TYPE I\n{word} x")).await;
                blocked(&mut c, &format!("TYPE I\0{word}")).await;
            }
        }
        // `gtrd` belongs to the start of a session with a GOT2000 and to nothing else.
        blocked(&mut c, "gtrd").await;
        assert_eq!(seen(&sim), before);
        c.leave().await;
    }
}

fn with((sim, ep): (FtpSim, Endpoint), driver: FtpDriver) -> (FtpSim, Endpoint, FtpDriver) {
    (sim, ep, driver)
}

#[tokio::test]
async fn permitted_commands_are_blocked_in_any_other_form() {
    let (sim, ep) = plain_modicon().await;
    let mut c = FtpClient::open(&ep, SCHNEIDER.0).await.unwrap();
    let before = seen(&sim);
    // No folder was entered yet, so the device would answer for a foreign one.
    for line in [
        "LIST",
        "NLST",
        "RETR Application.app",
        "SIZE Application.app",
    ] {
        blocked(&mut c, line).await;
    }
    assert_eq!(seen(&sim), before);
    c.enter("/usr/App").await.unwrap().unwrap();
    let before = seen(&sim);
    let long = format!("RETR {}.app", "x".repeat(600));
    for line in [
        "",
        " ",
        "QUIT ",
        "QUIT now",
        "quit",
        "TYPE",
        "TYPE A",
        "TYPE I N",
        "TYPE  I",
        "PASV 1",
        "LIST -a",
        "LIST /usr/pki",
        "LIST .",
        "NLST -l",
        "NLST /usr/pki",
        "CWD",
        "CWD ",
        "CWD ..",
        "CWD /",
        "CWD /usr",
        "CWD /usr/pki",
        "CWD /usr/App/..",
        "CWD /usr/App/",
        "CWD /usr/Fdr",
        "CWD /usr/Log/../pki",
        "CWD /usr/Log/a/b/c/d",
        "CWD /sys",
        "CWD /data",
        "CWD /sd0",
        "CWD usr/App",
        "CWD App",
        "RETR",
        "RETR ",
        "RETR own.key",
        "RETR ../pki/own.key",
        "RETR /usr/pki/own.key",
        "RETR /usr/App/Application.app",
        "RETR Application.app ",
        "RETR  Application.app",
        "RETR Application.err",
        "SIZE own.key",
        "SIZE ../pki/own.key",
        "USER otc-oku",
        "PASS x",
        "AUTH TLS",
        "PBSZ 0",
        "PROT P",
        "PROT C",
        "AUTH SSL",
        "PORT 127,0,0,1,4,1",
        "PORT 192,0,2,1,4,1",
        "EPSV",
        "EPRT |1|127.0.0.1|1025|",
        "FEAT",
        "SYST",
        "NOOP",
        "PWD",
        &long,
    ] {
        blocked(&mut c, line).await;
    }
    assert_eq!(seen(&sim), before);
    assert_eq!(c.command("QUIT").await.unwrap().code, 221);
}

#[tokio::test]
async fn a_name_or_password_never_leaves_before_encryption() {
    let (sim, ep) = modicon().await;
    let mut c = FtpClient::connect(&ep, SCHNEIDER.0).await.unwrap();
    for line in [
        "USER otc-oku",
        "PASS x",
        "PBSZ 0",
        "PROT P",
        "TYPE I",
        "PASV",
        "LIST",
        "CWD /usr/App",
    ] {
        blocked(&mut c, line).await;
    }
    assert_eq!(seen(&sim), [""; 0]);
}

#[tokio::test]
async fn an_error_never_shows_the_password() {
    let (_sim, ep) = plain_modicon().await;
    let mut c = FtpClient::open(&ep, SCHNEIDER.0).await.unwrap();
    let error = c.command("PASS Gizli parola 1").await.unwrap_err();
    assert_eq!(error, DriverError::Blocked("FTP PASS".into()));
}

#[tokio::test]
async fn all_functions_together_send_only_permitted_commands() {
    let mut lines = 0;
    for (sim, ep, driver) in [
        with(modicon().await, SCHNEIDER),
        with(plain_modicon().await, SCHNEIDER),
        with(start(FtpDevice::nj501()).await, QUICK_OMRON),
        with(panel("got2000").await, HMI),
        with(panel("weintek").await, HMI),
        with(panel("dop100").await, HMI),
    ] {
        for form in [ListForm::Unix, ListForm::Dos, ListForm::Other] {
            for passive in [true, false] {
                let ep = ep.clone().with_option("active", "on");
                {
                    let mut state = sim.device.state();
                    (state.list_form, state.knows_passive) = (form, passive);
                }
                driver.try_again(&ep).await;
                driver.identify(&ep).await.unwrap();
                driver.health(&ep).await.unwrap();
                let _ = driver.fingerprint(&ep).await;
                let _ = driver.read_io(&ep, &[]).await;
                // A panel whose list is not understood may end with nothing.
                let backup = capture(&driver, &ep).await;
                assert!(backup.is_ok() || form == ListForm::Other, "{backup:?}");
                driver.leave(&ep).await.unwrap();
            }
        }
        lines += only_permitted(&sim);
    }
    assert!(lines > 500, "{lines}");
}

/// Looks through everything that the device has heard, and returns the number of lines.
fn only_permitted(sim: &FtpSim) -> usize {
    let lines = permitted(sim);
    let state = sim.device.state();
    let ends = state.seen.iter().filter(|l| *l == "QUIT").count();
    assert_eq!(ends, state.sessions as usize, "each session was closed");
    lines
}

fn permitted(sim: &FtpSim) -> usize {
    let state = sim.device.state();
    let mut folder = "";
    for line in &state.seen {
        assert!(is_permitted(line, folder), "{line} in {folder}");
        folder = line.strip_prefix("CWD ").unwrap_or(folder);
    }
    assert_eq!(state.harm, [""; 0]);
    assert_eq!(state.open, 0, "every connection was given back");
    state.seen.len()
}

#[tokio::test]
async fn fetching_data_files_sends_only_permitted_commands() {
    let mut lines = 0;
    for kind in ["got2000", "weintek", "dop100"] {
        for form in [ListForm::Unix, ListForm::Dos, ListForm::Other] {
            for passive in [true, false] {
                let (sim, ep) = panel(kind).await;
                let ep = ep.with_option("active", "on");
                {
                    let mut state = sim.device.state();
                    (state.list_form, state.knows_passive) = (form, passive);
                    // Names that would be commands if they were taken as they are.
                    let line = "-rw-r--r--   1 root     root     1 Dec 28 12:00 ";
                    for name in ["../x.csv", "x.csv\r\nDELE y.csv", "/x.csv", "x;y.csv"] {
                        let folder = if kind == "got2000" { "A:/" } else { "/" };
                        let line = format!("{line}{name}");
                        state.extra_lines.push((folder.into(), line));
                    }
                }
                let mut haul = Haul::open(&ep, UNHURRIED).await.unwrap();
                let all: Vec<_> = (0..haul.files().len()).collect();
                for i in &all {
                    haul.fetch(*i, 1 << 20, true).await.unwrap();
                }
                haul.look_again(&all).await.unwrap();
                haul.close().await;
                lines += only_permitted(&sim);
            }
        }
    }
    assert!(lines > 300, "{lines}");
}

#[tokio::test]
async fn a_file_is_given_up_without_a_word() {
    for takes_offence in [false, true] {
        let (sim, ep) = panel("got2000").await;
        sim.device.edit_file("A:/alarm/LOG00001.CSV", &[b'1'; 5000]);
        {
            let mut state = sim.device.state();
            let how = Drip::of(1, Duration::from_millis(40));
            state.dripping.insert("A:/alarm/LOG00001.CSV".into(), how);
            state.takes_offence = takes_offence;
        }
        let limits = Limits {
            patience: Duration::from_millis(500),
            ..UNHURRIED
        };
        let mut haul = Haul::open(&ep, limits).await.unwrap();
        let all: Vec<_> = (0..haul.files().len()).collect();
        for i in &all {
            haul.fetch(*i, 1 << 20, true).await.unwrap();
        }
        assert_eq!(haul.slow(), 1);
        haul.look_again(&all).await.unwrap();
        haul.close().await;
        // A panel that takes offence ends its session itself.
        match takes_offence {
            true => assert!(permitted(&sim) > 10),
            false => assert!(only_permitted(&sim) > 10),
        }
    }
}

#[tokio::test]
async fn consent_to_encryption_is_not_yet_encryption() {
    let (sim, ep) = modicon().await;
    let mut c = FtpClient::connect(&ep, SCHNEIDER.0).await.unwrap();
    assert_eq!(c.command("AUTH TLS").await.unwrap().code, 234);
    for line in ["PBSZ 0", "PROT P", "USER otc-oku", "PASS x"] {
        blocked(&mut c, line).await;
    }
    assert_eq!(seen(&sim), ["AUTH TLS"]);
}
