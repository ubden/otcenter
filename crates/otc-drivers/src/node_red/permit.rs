//! The allow-list: method, path and content together, checked before a byte is sent.
//!
//! `POST /flows` replaces the program, and with it anybody can run commands on that
//! computer. It needs the permit of the restore workflow and the revision that was backed
//! up; there is no way to leave the revision out.

use std::fmt;

use otc_core::{DriverError, DriverResult, MaintenancePermit};
use serde_json::{Map, Value};

/// A node, a tab, a subflow or shared settings: Node-RED keeps all of them in one list.
pub type Node = Map<String, Value>;

/// Questions that only show something.
pub const QUESTIONS: [&str; 7] = [
    "/auth/login",
    "/settings",
    "/diagnostics",
    "/flows",
    "/flows/state",
    "/nodes",
    "/plugins",
];

/// What a sign-in asks for. A token with `read` cannot change anything, even when the
/// account could.
pub const READ_SCOPE: &str = "read";
/// Enough to put a program back and to check it. With `*` the token could install modules.
const WRITE_SCOPE: &str = "read flows.write";
const CLIENT: &str = "node-red-admin";

/// What the driver may want to put on the wire. The path is fixed in the program, so
/// nothing a device says can become part of it.
pub struct Request {
    pub method: &'static str,
    pub path: &'static str,
    pub body: Body,
}

pub enum Body {
    None,
    Form(Vec<(&'static str, String)>),
    Flows { rev: String, flows: Vec<Node> },
}

/// Leaves out the content, which can hold a password.
impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.method, self.path)
    }
}

impl Request {
    pub fn get(path: &'static str) -> Self {
        Self {
            method: "GET",
            path,
            body: Body::None,
        }
    }

    pub fn post(path: &'static str, body: Body) -> Self {
        Self {
            method: "POST",
            path,
            body,
        }
    }

    pub fn sign_in(rights: Rights, user: &str, password: &str) -> Self {
        let form = vec![
            ("client_id", CLIENT.to_owned()),
            ("grant_type", "password".to_owned()),
            ("scope", rights.scope().to_owned()),
            ("username", user.to_owned()),
            ("password", password.to_owned()),
        ];
        Self::post("/auth/token", Body::Form(form))
    }

    pub fn sign_out(token: &str) -> Self {
        Self::post(
            "/auth/revoke",
            Body::Form(vec![("token", token.to_owned())]),
        )
    }
}

#[derive(Clone, Copy)]
pub enum Rights<'p> {
    Read,
    /// Only the restore workflow can hand out a permit.
    Restore(&'p MaintenancePermit),
}

impl Rights<'_> {
    pub fn scope(self) -> &'static str {
        match self {
            Self::Read => READ_SCOPE,
            Self::Restore(_) => WRITE_SCOPE,
        }
    }
}

pub fn check(request: &Request, rights: Rights) -> DriverResult<()> {
    let allowed = match (request.method, request.path, &request.body) {
        ("GET", path, Body::None) => QUESTIONS.contains(&path),
        ("POST", "/auth/token", Body::Form(form)) => is_sign_in(form, rights),
        ("POST", "/auth/revoke", Body::Form(form)) => matches!(&form[..], [("token", _)]),
        ("POST", "/flows", Body::Flows { rev, .. }) => {
            matches!(rights, Rights::Restore(_)) && !rev.is_empty()
        }
        _ => false,
    };
    match allowed {
        true => Ok(()),
        false => Err(DriverError::Blocked(format!("{request:?}"))),
    }
}

fn is_sign_in(form: &[(&str, String)], rights: Rights) -> bool {
    let [
        ("client_id", client),
        ("grant_type", grant),
        ("scope", scope),
        ("username", _),
        ("password", _),
    ] = form
    else {
        return false;
    };
    client == CLIENT && grant == "password" && scope == rights.scope()
}
