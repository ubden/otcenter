//! What a device says about its files is not trusted.

use super::*;

#[tokio::test]
async fn names_that_lead_elsewhere_are_never_sent() {
    let (sim, ep) = plain_modicon().await;
    let names = [
        "../pki/own.key",
        "/usr/pki/own.key",
        "..\\pki\\own.key",
        "a\tb.log",
        "x.log ",
        "con:1.log",
        "../../sys/OS/x.log",
    ];
    {
        let mut state = sim.device.state();
        for folder in ["/usr/Log", "/usr/App", "/usr/Rcp"] {
            for name in names {
                for kind in ["-rw-r--r--", "drwxr-xr-x"] {
                    let line = format!("{kind} 1 root root 7 Jan  1 00:00 {name}");
                    state.extra_lines.push((folder.into(), line));
                }
            }
            let link = "lrwxrwxrwx 1 root root 7 Jan  1 00:00 keys.log -> /usr/pki/own.key";
            state.extra_lines.push((folder.into(), link.into()));
            state
                .extra_lines
                .push((folder.into(), "drwxr-xr-x 1 a a 7 Jan  1 00:00 ..".into()));
        }
    }
    let backup = capture(&SCHNEIDER, &ep).await.unwrap();
    for line in seen(&sim) {
        assert!(
            !line.contains("pki") && !line.contains("..") && !line.contains('\t'),
            "{line}"
        );
    }
    for a in &backup.artifacts {
        assert!(
            !a.path.contains("..") && a.path.starts_with("usr/"),
            "{}",
            a.path
        );
    }
    let said = backup
        .missing
        .iter()
        .any(|t| t.en.contains("does not know them"));
    assert!(said, "{:?}", backup.missing);
}

#[tokio::test]
async fn a_folder_that_never_ends_is_left_after_three_levels() {
    let (sim, ep) = plain_modicon().await;
    let deep = "/usr/Log/1/2/3/4/5/deep.log";
    sim.device.edit_file(deep, b"x");
    sim.device.edit_file("/usr/Log/1/2/3/here.log", b"x");
    let backup = capture(&SCHNEIDER, &ep).await.unwrap();
    let has = |name: &str| backup.artifacts.iter().any(|a| a.path.ends_with(name));
    assert!(has("1/2/3/here.log") && !has("deep.log"));
    assert!(!seen(&sim).contains(&"CWD /usr/Log/1/2/3/4".to_owned()));
}

#[tokio::test]
async fn files_come_from_the_device_and_from_nobody_else() {
    let (sim, ep) = plain_modicon().await;
    sim.device.state().trouble = Trouble::ForeignAddress;
    let backup = capture(&SCHNEIDER, &ep).await.unwrap();
    assert!(
        !backup.artifacts.is_empty(),
        "the address in the reply is not used"
    );
}

#[tokio::test]
async fn a_size_that_is_a_lie_spoils_the_backup() {
    let (sim, ep) = plain_modicon().await;
    {
        let mut state = sim.device.state();
        let file = state.files.get_mut("/usr/App/Application.app").unwrap();
        file.announced = Some(10);
    }
    let r = capture(&SCHNEIDER, &ep).await;
    assert!(
        matches!(&r, Err(DriverError::Precondition(text)) if text.contains("10 bytes")),
        "{r:?}"
    );

    // A log that grows while it is read is left out, and the rest stays.
    let (sim, ep) = panel("weintek").await;
    {
        let mut state = sim.device.state();
        let file = state.files.get_mut("/recipe/recipe.rcp").unwrap();
        file.announced = Some(10);
    }
    let backup = capture(&HMI, &ep).await.unwrap();
    assert_eq!(backup.artifacts.len(), 3);
    let said = backup
        .missing
        .iter()
        .any(|t| t.en.contains("they were being read: /recipe/recipe.rcp"));
    assert!(said, "{:?}", backup.missing);
}

#[tokio::test]
async fn a_file_that_is_listed_twice_is_read_once() {
    let (sim, ep) = plain_modicon().await;
    let line = "-rw-r--r-- 1 root root 150000 Dec  1 09:05 Application.app";
    let twice = ("/usr/App".to_owned(), line.to_owned());
    sim.device.state().extra_lines.push(twice);
    let backup = capture(&SCHNEIDER, &ep).await.unwrap();
    let names = backup.artifacts.iter().map(|a| &a.path);
    // The store of versions refuses a version with a name that comes twice.
    assert_eq!(names.filter(|p| p.ends_with("Application.app")).count(), 1);
    let read = seen(&sim)
        .into_iter()
        .filter(|l| l == "RETR Application.app");
    assert_eq!(read.count(), 1);
}

#[tokio::test]
async fn a_path_that_is_too_long_does_not_spoil_the_rest() {
    let (sim, ep) = plain_modicon().await;
    let long = "x".repeat(190);
    sim.device
        .edit_file(&format!("/usr/Log/{long}/{long}/{long}/a.log"), b"x");
    let backup = capture(&SCHNEIDER, &ep).await.unwrap();
    let has = |name: &str| backup.artifacts.iter().any(|a| a.path.ends_with(name));
    assert!(has("Application.app") && !has("a.log"));
    let said = backup.missing.iter().any(|t| t.en.contains(&long));
    assert!(said, "{:?}", backup.missing);
}

#[tokio::test]
async fn too_much_of_a_side_matter_does_not_spoil_the_look() {
    let (sim, ep) = modicon().await;
    let of = |line: &str| {
        line.split_once(' ')
            .map(|(f, l)| (f.to_owned(), l.to_owned()))
    };
    let mut lines: Vec<_> = (0..40)
        .filter_map(|n| {
            of(&format!(
                "/usr/Syslog -rw-r--r-- 1 root root 9 Dec  1 09:05 crash{n:02}.txt"
            ))
        })
        .collect();
    lines.extend(of(
        "/usr/Syslog -rw-r--r-- 1 root root 9 Dec  1 09:05 crash/../x.txt",
    ));
    sim.device.state().extra_lines = lines;
    let report = SCHNEIDER.health(&ep).await.unwrap();
    assert_eq!(report.diagnostics.len(), 11, "the answer and ten records");

    sim.device.edit_file("/sys/OS/Version.ini", &[b'x'; 70_000]);
    let id = SCHNEIDER.identify(&ep).await.unwrap();
    assert!(!id.extra.contains_key("version_ini"));
}
