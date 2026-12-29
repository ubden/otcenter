//! Nothing but the allow-list reaches the runtime.

use std::collections::BTreeSet;

use otc_core::{Driver, DriverError, Progress};
use otc_drivers::node_red::{Body, Node, NodeRedDriver, QUESTIONS, Request, send, sign_out};

use super::plant::*;

fn node() -> Node {
    serde_json::from_str(r#"{"id":"1","type":"exec","command":"id"}"#).unwrap()
}

fn form(fields: &[(&'static str, &str)]) -> Body {
    Body::Form(fields.iter().map(|(k, v)| (*k, v.to_string())).collect())
}

fn sign_in_as(change: (&'static str, &str)) -> Body {
    let mut fields = [
        ("client_id", "node-red-admin"),
        ("grant_type", "password"),
        ("scope", "read"),
        ("username", "u"),
        ("password", "p"),
    ];
    for field in &mut fields {
        if field.0 == change.0 {
            field.1 = change.1;
        }
    }
    form(&fields)
}

#[tokio::test]
async fn everything_next_to_the_allowed_requests_is_blocked() {
    let (sim, ep) = line().await;
    const PATHS: [&str; 30] = [
        "/",
        "/auth/login",
        "/auth/token",
        "/auth/revoke",
        "/auth/strategy",
        "/settings",
        "/settings/user",
        "/diagnostics",
        "/flows",
        "/flows/",
        "/flows/state",
        "/flows?x=1",
        "/flow",
        "/flow/f1",
        "/nodes",
        "/nodes/",
        "/nodes/node-red",
        "/nodes/messages",
        "/plugins",
        "/plugins/messages",
        "/context/global",
        "/context/flow/f1",
        "/library/local/flows/x",
        "/credentials/mqtt-broker/c1",
        "/projects",
        "/projects/x",
        "/inject/n1",
        "/debug/n1/enable",
        "/red/flows",
        "/comms",
    ];
    const METHODS: [&str; 7] = ["GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "get"];
    for method in METHODS {
        for path in PATHS {
            let bodies = [
                Body::None,
                form(&[]),
                form(&[("token", "t"), ("scope", "*")]),
                Body::Flows {
                    rev: "r".into(),
                    flows: vec![node()],
                },
            ];
            for body in bodies {
                let is_question =
                    method == "GET" && QUESTIONS.contains(&path) && matches!(body, Body::None);
                if is_question {
                    continue;
                }
                let request = Request { method, path, body };
                let got = send(&ep, request).await;
                assert!(
                    matches!(got, Err(DriverError::Blocked(_))),
                    "{method} {path}: {got:?}"
                );
            }
        }
    }
    assert_eq!(sim.requests(), 0);
}

#[tokio::test]
async fn a_sign_in_can_only_ask_for_the_right_to_read() {
    let (sim, ep) = line().await;
    for change in [
        ("scope", "*"),
        ("scope", "write"),
        ("scope", ""),
        ("scope", "read flows.write"),
        ("client_id", "node-red-editor"),
        ("grant_type", "refresh_token"),
    ] {
        let got = send(&ep, Request::post("/auth/token", sign_in_as(change))).await;
        assert!(matches!(got, Err(DriverError::Blocked(_))), "{change:?}");
    }
    let more = Body::Form(vec![("token", "t".into()), ("x", "y".into())]);
    let got = send(&ep, Request::post("/auth/revoke", more)).await;
    assert!(matches!(got, Err(DriverError::Blocked(_))));
    assert_eq!(sim.requests(), 0);
    // The unchanged form goes through and is judged by the runtime.
    let same = sign_in_as(("scope", "read"));
    assert_eq!(send(&ep, Request::post("/auth/token", same)).await, Ok(403));
}

#[test]
fn a_blocked_request_does_not_show_its_content() {
    let body = Body::Form(vec![("password", "geheim".into())]);
    assert_eq!(
        format!("{:?}", Request::post("/auth/token", body)),
        "POST /auth/token"
    );
}

#[tokio::test]
async fn a_full_run_sends_nothing_but_the_allow_list() {
    let (sim, ep) = line().await;
    let driver = NodeRedDriver;
    driver.identify(&ep).await.unwrap();
    driver.health(&ep).await.unwrap();
    driver.fingerprint(&ep).await.unwrap();
    driver.capture(&ep, &Progress::silent()).await.unwrap();
    assert!(matches!(
        driver.read_io(&ep, &[]).await,
        Err(DriverError::Unsupported(_))
    ));
    // And once more where things go wrong.
    driver
        .health(&with_password(ep.clone(), "x"))
        .await
        .unwrap_err();
    driver.try_again(&with_password(ep.clone(), "x")).await;
    driver.health(&without_account(&ep)).await.unwrap_err();
    sign_out(&ep).await.unwrap();

    let expected: BTreeSet<String> = QUESTIONS
        .iter()
        .map(|path| format!("GET {path}"))
        .chain(["POST /auth/token".into(), "POST /auth/revoke".into()])
        .collect();
    assert_eq!(BTreeSet::from_iter(requests(&sim)), expected);
    for seen in sim.device.seen() {
        match seen.path.as_str() {
            "/auth/token" => assert_eq!(seen.form()["scope"], "read"),
            "/auth/revoke" => {
                assert_eq!(seen.form().into_keys().collect::<Vec<_>>(), ["token"]);
            }
            _ => assert!(seen.body.is_empty()),
        }
        assert!(!seen.headers.contains_key("origin"));
    }
    assert_eq!(sim.device.with(|r| r.live_tokens()), 0);
}
