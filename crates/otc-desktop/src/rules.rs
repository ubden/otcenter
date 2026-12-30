//! What the window lets through: addresses, keys and commands of the browser.

/// Where an address belongs.
#[derive(Debug, PartialEq, Eq)]
pub enum Way {
    Here,
    /// The browser or the mail program the person normally uses.
    Browser,
    Nowhere,
}

/// `server` is an address without a path, such as `http://127.0.0.1:8470`.
pub fn way(address: &str, server: &str) -> Way {
    if is_own(address, server) {
        return Way::Here;
    }
    let lower = address.to_ascii_lowercase();
    if let Some(to) = lower.strip_prefix("mailto:") {
        // Only an address: more could fill in a letter or name a file to go with it.
        let plain = |c: char| c.is_ascii_alphanumeric() || "@.-_+".contains(c);
        return match to.contains('@') && to.chars().all(plain) {
            true => Way::Browser,
            false => Way::Nowhere,
        };
    }
    let web = lower.starts_with("http://") || lower.starts_with("https://");
    match web && !address.contains(|c: char| c.is_control() || c.is_whitespace() || c == '"') {
        true => Way::Browser,
        false => Way::Nowhere,
    }
}

pub fn is_own(address: &str, server: &str) -> bool {
    address
        .strip_prefix(server)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '?', '#']))
}

/// Files come only from the own server, or are made by its page.
pub fn may_save(address: &str, server: &str) -> bool {
    is_own(address.strip_prefix("blob:").unwrap_or(address), server)
}

/// Keys of the browser that make sense in a program. The page sees every key first, so a
/// panel under control gets all of them.
pub fn browser_key(key: u16, ctrl: bool, shift: bool, alt: bool) -> bool {
    const ESCAPE: u16 = 0x1B;
    const NUMBER_BLOCK_0: u8 = 0x60;
    const F1: u16 = 0x70;
    const F3: u16 = 0x72;
    const F5: u16 = 0x74;
    const F24: u16 = 0x87;
    // Back and forward, and letters written with AltGr.
    if alt {
        return true;
    }
    if (F1..=F24).contains(&key) {
        return key == F5 || (key == F3 && !ctrl);
    }
    match u8::try_from(key) {
        // The window has its own way back to the usual size.
        Ok(NUMBER_BLOCK_0) if ctrl => false,
        // Editing, find, print and reload.
        Ok(key @ (b'A'..=b'Z' | b'0'..=b'9')) if ctrl => match shift {
            false => b"ACFGPRVXYZ".contains(&key),
            true => b"VZ".contains(&key),
        },
        // The task manager of the browser.
        _ => !(key == ESCAPE && shift),
    }
}

/// Entries of the context menu that belong to a text field, by the name WebView2 gives them.
pub fn menu_entry(name: &str) -> bool {
    matches!(
        name,
        "undo" | "redo" | "cut" | "copy" | "paste" | "pasteAndMatchStyle" | "selectAll"
    ) || (cfg!(debug_assertions) && name == "inspectElement")
}

/// The interface writes the number of devices that need somebody at the front of its title.
pub fn troubles(title: &str) -> u32 {
    let number = title.strip_prefix('(').and_then(|t| t.split_once(')'));
    number.and_then(|(n, _)| n.parse().ok()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_own_server_is_shown() {
        let server = "http://127.0.0.1:8470";
        for own in ["", "/", "/cihaz/1/ekran?x=1", "#a", "?q"] {
            assert_eq!(way(&format!("{server}{own}"), server), Way::Here);
        }
        for other in [
            "http://127.0.0.1:84701/",
            "http://127.0.0.1:8470@evil.example/",
            "http://127.0.0.1:8470.evil.example/",
            "http://127.0.0.1/",
            "https://127.0.0.1:8470/",
            "http://192.168.1.20/",
            "HTTPS://support.industry.siemens.com/",
            "mailto:support@ubden.com",
        ] {
            assert_eq!(way(other, server), Way::Browser, "{other}");
        }
        for never in [
            "file:///C:/Windows/System32/calc.exe",
            "ms-settings:",
            "javascript:alert(1)",
            "edge://settings",
            "data:text/html,x",
            "https://a.example/\" --x",
            "mailto:a@b.example?attach=C:/x",
            "mailto:a@b.example%20/x",
            "mailto:",
            "",
        ] {
            assert_eq!(way(never, server), Way::Nowhere, "{never}");
        }
    }

    #[test]
    fn only_files_of_the_own_server_are_saved() {
        let server = "http://127.0.0.1:8470";
        for own in ["/api/v1/versions/1/zip", "/"] {
            assert!(may_save(&format!("{server}{own}"), server));
            assert!(may_save(&format!("blob:{server}{own}"), server));
        }
        for other in [
            "https://a.example/tool.exe",
            "blob:https://a.example/1",
            "http://127.0.0.1:84701/x",
            "data:text/plain,x",
            "file:///C:/x",
            "",
        ] {
            assert!(!may_save(other, server), "{other}");
        }
    }

    #[test]
    fn keys_of_a_program_stay_and_those_of_a_browser_go() {
        let ctrl = |key: u8| browser_key(key.into(), true, false, false);
        for key in *b"ACFPRVXYZ" {
            assert!(ctrl(key), "Ctrl+{}", key as char);
        }
        // Zoom, end, arrows, backspace, F5.
        for key in [0xBB, 0xBD, 0x6B, 0x6D, 0x23, 0x25, 0x08, 0x74] {
            assert!(ctrl(key), "Ctrl {key:#x}");
        }
        // Save, open, source, downloads, history, new window, tab numbers, F4.
        for key in *b"SOUJHNTWDEL10" {
            assert!(!ctrl(key), "Ctrl+{}", key as char);
        }
        assert!(!ctrl(0x73));
        let plain = |key| browser_key(key, false, false, false);
        assert!(plain(0x74) && plain(0x0D) && plain(0x41) && plain(0x1B));
        // F1, F6, F7, F11, F12.
        for key in [0x70, 0x75, 0x76, 0x7A, 0x7B] {
            assert!(!plain(key), "{key:#x}");
        }
        // Developer tools and the task manager of the browser.
        for key in *b"IJCPNTRB" {
            assert!(!browser_key(key.into(), true, true, false));
        }
        assert!(!browser_key(0x1B, false, true, false));
        assert!(browser_key(0xBB, true, true, false));
        assert!(browser_key(0x25, false, false, true));
        assert!(browser_key(b'Q'.into(), true, false, true), "AltGr+Q");
    }

    #[test]
    fn the_menu_only_edits() {
        assert!(menu_entry("copy") && menu_entry("paste"));
        for name in ["reload", "back", "saveAs", "print", "viewSource", "share"] {
            assert!(!menu_entry(name));
        }
    }

    #[test]
    fn the_title_counts_troubles() {
        assert_eq!(troubles("(3) Genel bakış · OTCenter"), 3);
        for none in ["OTCenter", "(x) OTCenter", "(3 OTCenter", ""] {
            assert_eq!(troubles(none), 0);
        }
    }
}
