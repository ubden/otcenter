//! Where the window was, for each arrangement of screens.

use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

/// In real pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    pub whole: Area,
    /// Without the taskbar.
    pub free: Area,
    pub dpi: u32,
    pub primary: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    #[serde(flatten)]
    pub area: Area,
    pub maximised: bool,
}

const LAYOUTS: usize = 12;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    pub zoom: Option<f64>,
    /// The arrangement used last stands at the end.
    places: Vec<(String, Place)>,
}

impl Memory {
    /// A damaged file only costs the place of the window.
    pub fn read(file: &Path) -> Self {
        let text = fs::read(file).unwrap_or_default();
        serde_json::from_slice(&text).unwrap_or_default()
    }

    pub fn write(&self, file: &Path) {
        let fresh = file.with_extension("new");
        let text = serde_json::to_vec_pretty(self).unwrap_or_default();
        let _ = fs::write(&fresh, text).and_then(|()| fs::rename(&fresh, file));
    }

    pub fn keep(&mut self, screens: &[Screen], place: Place) {
        let layout = layout(screens);
        self.places.retain(|(name, _)| *name != layout);
        self.places.push((layout, place));
        let many = self.places.len().saturating_sub(LAYOUTS);
        self.places.drain(..many);
    }

    /// Always inside the free part of one screen.
    pub fn place(&self, screens: &[Screen]) -> Place {
        let layout = layout(screens);
        let known = self.places.iter().find(|(name, _)| *name == layout);
        match known {
            Some((_, place)) => Place {
                area: fit(place.area, screens),
                ..*place
            },
            None => Place {
                area: usual(screens),
                maximised: false,
            },
        }
    }
}

fn layout(screens: &[Screen]) -> String {
    let mut names: Vec<_> = screens
        .iter()
        .map(|Screen { whole: a, dpi, .. }| {
            format!("{}x{}+{}+{}@{dpi}", a.width, a.height, a.x, a.y)
        })
        .collect();
    names.sort();
    names.join(" ")
}

fn usual(screens: &[Screen]) -> Area {
    let first = screens.iter().find(|s| s.primary).or(screens.first());
    let Some(Screen { free, dpi, .. }) = first else {
        return Area {
            width: 1280,
            height: 820,
            ..Area::default()
        };
    };
    let scaled = |n: i32| n * *dpi as i32 / 96;
    let width = scaled(1360).min(free.width * 9 / 10);
    let height = scaled(880).min(free.height * 9 / 10);
    Area {
        x: free.x + (free.width - width) / 2,
        y: free.y + (free.height - height) / 2,
        width,
        height,
    }
}

fn shared(a: Area, b: Area) -> i64 {
    let along = |a: i32, a_size: i32, b: i32, b_size: i32| {
        i64::from((a + a_size).min(b + b_size) - a.max(b)).max(0)
    };
    along(a.x, a.width, b.x, b.width) * along(a.y, a.height, b.y, b.height)
}

/// Moves and shrinks an area until it lies on the screen that shows most of it.
pub fn fit(area: Area, screens: &[Screen]) -> Area {
    let best = screens.iter().max_by_key(|s| shared(area, s.free));
    let Some(Screen { free, .. }) = best.filter(|s| shared(area, s.free) > 0) else {
        return usual(screens);
    };
    let width = area.width.min(free.width);
    let height = area.height.min(free.height);
    Area {
        x: area.x.clamp(free.x, free.x + free.width - width),
        y: area.y.clamp(free.y, free.y + free.height - height),
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn area(x: i32, y: i32, width: i32, height: i32) -> Area {
        Area {
            x,
            y,
            width,
            height,
        }
    }

    fn screen(x: i32, width: i32, height: i32, dpi: u32) -> Screen {
        Screen {
            whole: area(x, 0, width, height),
            free: area(x, 0, width, height - 40),
            dpi,
            primary: x == 0,
        }
    }

    #[test]
    fn each_arrangement_of_screens_has_its_own_place() {
        let desk = [screen(0, 1920, 1080, 96), screen(1920, 2560, 1440, 120)];
        let laptop = [screen(0, 1920, 1080, 96)];
        let mut memory = Memory::default();
        let right = Place {
            area: area(2000, 100, 1200, 900),
            maximised: true,
        };
        let left = Place {
            area: area(10, 10, 800, 600),
            maximised: false,
        };
        memory.keep(&desk, right);
        memory.keep(&laptop, left);
        assert_eq!(memory.place(&desk), right);
        assert_eq!(memory.place(&laptop), left);
        // Windows does not always name the screens in the same order.
        let turned = [desk[1], desk[0]];
        assert_eq!(memory.place(&turned), right);

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("window.json");
        memory.zoom = Some(1.25);
        memory.write(&file);
        assert_eq!(Memory::read(&file), memory);
        fs::write(&file, "{").unwrap();
        assert_eq!(Memory::read(&file), Memory::default());
    }

    #[test]
    fn old_arrangements_are_forgotten() {
        let mut memory = Memory::default();
        let place = Place {
            area: area(5, 5, 700, 500),
            maximised: false,
        };
        for n in 0..40 {
            memory.keep(&[screen(0, 1000 + n, 1000, 96)], place);
        }
        assert_eq!(memory.places.len(), LAYOUTS);
        assert_eq!(memory.place(&[screen(0, 1039, 1000, 96)]), place);
    }

    #[test]
    fn the_window_is_always_on_a_screen() {
        let screens = [screen(-1280, 1280, 1024, 96), screen(0, 1920, 1080, 96)];
        for wild in [
            area(5000, 5000, 800, 600),
            area(-32000, -32000, 160, 30),
            area(1900, 1030, 800, 600),
            area(-300, -200, 900, 700),
            area(100, 100, 9000, 9000),
            area(0, 0, 0, 0),
        ] {
            let a = fit(wild, &screens);
            let inside = |s: &Screen| shared(a, s.free) == i64::from(a.width) * i64::from(a.height);
            assert!(a.width > 0 && a.height > 0, "{wild:?} {a:?}");
            assert!(screens.iter().any(inside), "{wild:?} {a:?}");
        }
        // What fits stays.
        let fine = area(-1200, 30, 1000, 700);
        assert_eq!(fit(fine, &screens), fine);
    }

    #[test]
    fn the_first_size_follows_the_screen() {
        let a = Memory::default().place(&[screen(0, 3840, 2160, 192)]).area;
        assert_eq!((a.width, a.height), (2720, 1760));
        let a = Memory::default().place(&[screen(0, 1024, 768, 96)]).area;
        assert_eq!((a.width, a.height), (921, 655));
        assert_eq!(usual(&[]).width, 1280);
    }
}
