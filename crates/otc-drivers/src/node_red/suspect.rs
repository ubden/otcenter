//! Finds nodes that look as if somebody typed a password into them.
//!
//! People write passwords into Function nodes and addresses, where Node-RED does not know
//! them as such. Our history is not encrypted, so the backup warns. It names the node and
//! never the value. This is a guess: it can miss one and it can be wrong.

use serde_json::Value;

use super::{permit::Node, program::text, text::clean};

const WORDS: [&str; 9] = [
    "password", "passwd", "passwort", "parola", "sifre", "şifre", "secret", "token", "apikey",
];
/// `tokenType` or `password_url` describe a password and hold none.
const HARMLESS_ENDS: [&str; 7] = ["type", "url", "name", "field", "label", "id", "length"];
/// How far a value is looked at.
const REACH: usize = 200;

pub fn suspects(flows: &[Node]) -> Vec<String> {
    let found = flows.iter().filter(|n| object_has_secret(n));
    found.map(title).collect()
}

fn title(node: &Node) -> String {
    let name = match text(node, "type") {
        "tab" => text(node, "label"),
        _ => text(node, "name"),
    };
    let name = if name.is_empty() {
        text(node, "id")
    } else {
        name
    };
    format!("{} \"{}\"", clean(text(node, "type"), 40), clean(name, 40))
}

fn object_has_secret(object: &Node) -> bool {
    // {"name": "PASSWORD", "value": "...", "type": "str"} and {"p": "token", "to": "..."}.
    let is_plain = |key: &str| matches!(text(object, key), "" | "str" | "json");
    let pair = [("value", "type"), ("to", "tot"), ("v", "vt")]
        .iter()
        .any(|(value, kind)| is_plain(kind) && is_filled(text(object, value)));
    let named = ["name", "p", "key"]
        .iter()
        .any(|key| names_a_secret(text(object, key)));
    pair && named
        || object.iter().any(|(key, value)| match value {
            Value::String(s) => names_a_secret(key) && is_filled(s) || text_has_secret(s),
            other => value_has_secret(other),
        })
}

fn value_has_secret(value: &Value) -> bool {
    match value {
        Value::String(s) => text_has_secret(s),
        Value::Array(list) => list.iter().any(value_has_secret),
        Value::Object(object) => object_has_secret(object),
        _ => false,
    }
}

fn text_has_secret(text: &str) -> bool {
    assigns_a_secret(text) || shows_a_header(text) || address_has_password(text)
}

fn names_a_secret(name: &str) -> bool {
    let name = name.rsplit('.').next().unwrap_or(name).to_lowercase();
    let name = name.replace(['_', '-'], "");
    matches!(name.as_str(), "pass" | "pw" | "pwd")
        || WORDS.iter().any(|w| name.contains(w))
            && !HARMLESS_ENDS.iter().any(|end| name.ends_with(end))
}

/// Neither empty nor filled in later: `${PASSWORD}`, `{{password}}`.
fn is_filled(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty() && !value.starts_with(['$', '{', '*']) && value != "__PWD__"
}

/// `password = "..."`, `pass: '...'` or `"token": "..."`.
fn assigns_a_secret(text: &str) -> bool {
    let is_name = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-');
    let mut rest = text;
    while let Some(start) = rest.find(is_name) {
        rest = &rest[start..];
        let end = rest.find(|c| !is_name(c)).unwrap_or(rest.len());
        let (name, after) = rest.split_at(end);
        rest = after;
        if name.len() <= 64 && names_a_secret(name) && is_given_a_text(after) {
            return true;
        }
    }
    false
}

fn is_given_a_text(after: &str) -> bool {
    let after = after.trim_start_matches(['"', '\'', '`', ']', ' ', '\t']);
    let Some(after) = after.strip_prefix(['=', ':']) else {
        return false;
    };
    let after = after.trim_start_matches([' ', '\t']);
    let Some(quote) = after.chars().next().filter(|c| "\"'`".contains(*c)) else {
        return false;
    };
    let mut parts = after[1..].splitn(2, quote);
    matches!((parts.next(), parts.next()), (Some(value), Some(_))
        if value.len() <= REACH && !value.contains('\n') && is_filled(value))
}

/// `Bearer abc...` and `Basic abc...`.
fn shows_a_header(text: &str) -> bool {
    ["Bearer ", "Basic "].iter().any(|kind| {
        text.match_indices(kind).any(|(at, _)| {
            let value = text[at + kind.len()..].bytes();
            let fits = |b: &u8| b.is_ascii_alphanumeric() || b"-._~+/=".contains(b);
            let value: Vec<u8> = value.take(REACH).take_while(fits).collect();
            value.len() >= 12 && value.iter().any(|b| b.is_ascii_digit() || *b == b'=')
        })
    })
}

/// `mqtt://user:password@host`.
fn address_has_password(text: &str) -> bool {
    text.match_indices("://").any(|(at, _)| {
        let account = text[at + 3..].chars().take(REACH);
        let account: String = account
            .take_while(|c| !c.is_whitespace() && !"/\"'`?#".contains(*c))
            .collect();
        account
            .rsplit_once('@')
            .and_then(|(account, _)| account.split_once(':'))
            .is_some_and(|(_, password)| is_filled(password))
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn is_suspect(node: Value) -> bool {
        !suspects(&[serde_json::from_value(node).unwrap()]).is_empty()
    }

    #[test]
    fn typed_in_passwords_are_noticed() {
        for node in [
            json!({"func": "const password = \"abc123\";"}),
            json!({"func": "let dbPassword='x9';"}),
            json!({"func": "opts = {user: 'a', pass: `b1`};"}),
            json!({"func": "h[\"api-key\"] = \"77\";"}),
            json!({"func": "// Şifre: \"dolum2\""}),
            json!({"finalize": "msg.TOKEN = 'abc'"}),
            json!({"url": "http://admin:1234@10.0.0.4/x"}),
            json!({"connection": "opc.tcp://u:p@10.0.0.4:4840"}),
            json!({"headers": [{"valueValue": "Bearer eyJhbGciOiJIUzI1NiJ9.e30.x"}]}),
            json!({"headers": {"Authorization": "Basic YWRtaW46MTIzNA=="}}),
            json!({"env": [{"name": "DB_PASSWORD", "type": "str", "value": "x"}]}),
            json!({"rules": [{"t": "set", "p": "auth.password", "to": "x", "tot": "str"}]}),
            json!({"token": "abc"}),
        ] {
            assert!(is_suspect(node.clone()), "{node}");
        }
    }

    #[test]
    fn talking_about_passwords_is_no_password() {
        for node in [
            json!({"func": "if (password === \"\") return null;"}),
            json!({"func": "const password = env.get(\"PASSWORD\");"}),
            json!({"func": "msg.password = \"\"; node.warn('token');"}),
            json!({"func": "const url = `http://${user}:${pw}@host`;"}),
            json!({"tokenType": "msg", "secretName": "a"}),
            json!({"url": "http://10.0.0.4:1880/a@b", "topic": "Basic values"}),
            json!({"env": [{"name": "PASSWORD", "type": "cred"}]}),
            json!({"env": [{"name": "TOKEN", "type": "env", "value": "TOKEN"}]}),
            json!({"info": "Bearer of good news, Basic information about it"}),
        ] {
            assert!(!is_suspect(node.clone()), "{node}");
        }
    }

    #[test]
    fn the_node_is_named_and_the_value_is_not() {
        let node =
            json!({"id": "a1", "type": "function", "name": "login", "func": "pw = 'geheim'"});
        let found = suspects(&[serde_json::from_value(node).unwrap()]);
        assert_eq!(found, ["function \"login\""]);
    }

    #[test]
    fn long_texts_are_read_in_one_go() {
        let started = std::time::Instant::now();
        for text in ["password=\"", "://a:", "Bearer a", "token", "a "] {
            std::hint::black_box(text_has_secret(&text.repeat(200_000 / text.len())));
        }
        assert!(started.elapsed().as_secs() < 10);
    }
}
