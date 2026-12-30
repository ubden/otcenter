//! The two allow-lists side by side: every topic, content, delivery and flag that either
//! of them knows, and their neighbours.

use otc_core::{DriverError, MaintenancePermit, PermitGates};

use super::{
    super::super::permit::{self as monitor, Packet},
    job::{
        Order,
        tests::{der, job},
    },
    permit::{Allowed, Command, Rights, check},
};

const SIG: &str = r#","sig":"MAYCAQECAQE=""#;
const BOARD: &str = "dolum-1";
const LIVE: &str = r#"{"v":1,"id":"7f3a","every_ms":1000,"for_s":20}"#;

fn permit(job: &str, device: &str) -> MaintenancePermit {
    MaintenancePermit::issue(PermitGates {
        job_id: job.into(),
        device_id: device.into(),
        typed_name_matches: true,
        safety_acknowledged: true,
        current_state_saved: true,
        identity_matches: true,
        no_safety_program: true,
    })
    .unwrap()
}

fn order(device: &str) -> Order {
    Order::sign(job(device), |_| Ok(der())).unwrap()
}

/// Topic and content of a command as the loader writes it.
fn written(command: Command<'_>, board: &str) -> (String, String) {
    match command.packet(board, "b21c") {
        Packet::Publish {
            topic,
            payload,
            qos: 1,
            retain: false,
        } => (topic, String::from_utf8(payload).unwrap()),
        other => panic!("{other:?}"),
    }
}

fn commands(board: &str) -> [(String, String); 3] {
    let order = order(board);
    [
        written(Command::Load(&order), board),
        written(Command::Restart(&order, "b21c"), board),
        written(Command::Confirm(&order), board),
    ]
}

#[test]
fn no_message_passes_both_lists_and_only_the_known_ones_pass_one() {
    let own = commands(BOARD);
    let heads = [
        "otc/v1/dolum-1/",
        "otc/v1/dolum-2/",
        "otc/v1/dolum-1/dolum-1/",
        "otc/v1/+/",
        "otc/v1/#/",
        "otc/v1//",
        "otc/v1/DOLUM-1/",
        "otc/v2/dolum-1/",
        "/otc/v1/dolum-1/",
        "cmnd/dolum-1/",
        "",
    ];
    let tails = [
        "cmd/load",
        "cmd/restart",
        "cmd/confirm",
        "cmd/pins",
        "cmd/pin",
        "cmd/load/",
        "cmd/load/x",
        "cmd/Load",
        "cmd/+",
        "cmd/#",
        "cmd",
        "cmd/",
        "status",
        "health",
        "pins",
        "reply/b21c",
        "reply/+",
        "#",
        "Power",
        "",
    ];
    let mut contents: Vec<String> = own.iter().map(|(_, c)| c.clone()).collect();
    contents.extend(commands("dolum-2").map(|(_, c)| c));
    contents.extend([LIVE, "", "{}", "ON", "null"].map(String::from));
    let (mut loads, mut looks) = (0, 0);
    for topic in heads.iter().flat_map(|h| tails.map(|t| format!("{h}{t}"))) {
        for content in &contents {
            for (qos, retain) in [0, 1, 2].into_iter().flat_map(|q| [(q, false), (q, true)]) {
                let packet = Packet::Publish {
                    topic: topic.clone(),
                    payload: content.clone().into_bytes(),
                    qos,
                    retain,
                };
                let right = qos == 1 && !retain;
                let load = right && own.iter().any(|(t, c)| (t, c) == (&topic, content));
                let boards = ["otc/v1/dolum-1/cmd/pins", "otc/v1/dolum-2/cmd/pins"];
                let look = right && boards.contains(&&*topic) && content == LIVE;
                assert_eq!(check(BOARD, &packet).is_ok(), load, "{packet:?}");
                assert_eq!(monitor::check(&packet).is_ok(), look, "{packet:?}");
                loads += u32::from(load);
                looks += u32::from(look);
            }
        }
    }
    // Restart and confirmation name the board only in what is signed, which this list does not
    // check. So the contents for both boards are the same.
    assert_eq!((loads, looks), (5, 2));
}

#[test]
fn a_retained_command_is_impossible() {
    let permit = permit("job-1", "device-1");
    let rights = Rights::new(BOARD, &permit);
    for (topic, content) in commands(BOARD) {
        let packet = |retain| Packet::Publish {
            topic: topic.clone(),
            payload: content.clone().into_bytes(),
            qos: 1,
            retain,
        };
        // What is let through has no flag any more that somebody could set.
        let Allowed { topic: to, payload } = rights.allow(&permit, packet(false)).unwrap();
        assert_eq!((to, payload), (topic.clone(), content.clone().into_bytes()));
        let refused = rights.allow(&permit, packet(true));
        assert!(matches!(refused, Err(DriverError::Blocked(_))), "{topic}");
        assert!(monitor::check(&packet(true)).is_err());
    }
}

#[test]
fn what_looks_like_a_command_is_blocked() {
    let [load, restart, confirm] = commands(BOARD);
    let elf = "4e".repeat(32);
    let foreign = commands("dolum-2")[0].1.clone();
    let wrong = [
        (&load, foreign),
        (&load, load.1.replace("\"v\":1", "\"v\":2")),
        (&load, load.1.replace("b21c", "b21c/x")),
        (&load, load.1.replace("b21c", "")),
        (&load, load.1.replace("https:", "http:")),
        (&load, load.1.replace("MAYC", "AAAA")),
        (&load, load.1.replace("MAYC", "!")),
        (
            &load,
            load.1.replace("\"v\":1", "\"v\":1,\"pins\":{\"GPIO25\":1}"),
        ),
        (&load, load.1.replace("\\\"n\\\":42", "\\\"n\\\":0")),
        (
            &load,
            load.1
                .replace("\\\"n\\\":42", "\\\"n\\\":42,\\\"force\\\":true"),
        ),
        (&load, format!("{}{}", load.1, " ".repeat(9000))),
        (&restart, restart.1.replace("b21c", "+")),
        (&restart, restart.1.replace("\"v\":1", "\"v\":2")),
        (&restart, restart.1.replace(",\"load\":\"b21c\"", "")),
        (&restart, restart.1.replace("}", ",\"now\":true}")),
        (&confirm, confirm.1.replace(&elf, "4e")),
        (&confirm, confirm.1.replace(&elf, &"0".repeat(64))),
        (&confirm, confirm.1.replace(&elf, &elf.to_uppercase())),
        (&confirm, confirm.1.replace("\"v\":1", "\"v\":2")),
        // Without a signature, with something else in its place, or with two.
        (&restart, restart.1.replace(SIG, "")),
        (&restart, restart.1.replace("MAYC", "AAAA")),
        (&restart, restart.1.replace("MAYC", "!")),
        (&restart, restart.1.replace("}", &format!("{SIG}}}"))),
        (&confirm, confirm.1.replace(SIG, "")),
        (&confirm, confirm.1.replace("MAYC", "AAAA")),
        (&confirm, confirm.1.replace("MAYC", "!")),
        (&confirm, confirm.1.replace("}", &format!("{SIG}}}"))),
    ];
    for ((topic, right), content) in wrong {
        assert_ne!(*right, content);
        let packet = Packet::Publish {
            topic: topic.clone(),
            payload: content.into_bytes(),
            qos: 1,
            retain: false,
        };
        let answer = check(BOARD, &packet);
        assert!(matches!(answer, Err(DriverError::Blocked(_))), "{packet:?}");
    }
}

#[test]
fn it_listens_to_one_board_only() {
    let listen = |filters: &[&str]| {
        let filters = filters.iter().map(|f| f.to_string()).collect();
        check(BOARD, &Packet::Subscribe(filters))
    };
    let (status, replies) = ("otc/v1/dolum-1/status", "otc/v1/dolum-1/reply/+");
    assert_eq!(listen(&[status, replies]), Ok(()));
    for wrong in [
        "#",
        "otc/v1/+/status",
        "otc/v1/dolum-1/#",
        "otc/v1/dolum-1/cmd/#",
        "otc/v1/dolum-1/pins",
        "otc/v1/dolum-2/status",
        "",
    ] {
        assert!(matches!(
            listen(&[status, wrong]),
            Err(DriverError::Blocked(_))
        ));
    }
    assert!(check(BOARD, &Packet::Unsubscribe(vec![status.into()])).is_err());
}

#[test]
fn a_permit_opens_only_its_own_load() {
    let own = permit("job-1", "device-1");
    let rights = Rights::new(BOARD, &own);
    let order = order(BOARD);
    let packet = || Command::Restart(&order, "b21c").packet(BOARD, "c03d");
    assert!(rights.allow(&own, packet()).is_ok());
    assert!(rights.allow(&permit("job-1", "device-1"), packet()).is_ok());
    for other in [permit("job-2", "device-1"), permit("job-1", "device-2")] {
        let answer = rights.allow(&other, packet());
        assert!(matches!(answer, Err(DriverError::Blocked(_))));
    }
    let listen = Packet::Subscribe(vec!["otc/v1/dolum-1/status".into()]);
    assert!(rights.allow(&own, listen).is_err());
}
