use std::collections::HashMap;

use otc_core::{Family, Model, Vendor, VendorFile};
use otc_store::now_ms;
use rust_embed::RustEmbed;
use serde::Serialize;
use ts_rs::TS;

#[derive(RustEmbed)]
#[folder = "../../library/"]
#[include = "*.json"]
struct Files;

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct LibraryData {
    pub vendors: Vec<VendorFile>,
}

/// Every device the user can pick, read once at start.
pub struct Library {
    pub data: LibraryData,
    /// The same data as JSON, because the UI fetches all of it at once.
    pub json: String,
    /// Changes with the content and with every start, which is often enough for a local program.
    pub etag: String,
    /// Model id to vendor, family and model position.
    index: HashMap<String, (usize, usize, usize)>,
}

impl Library {
    pub fn load() -> Result<Self, String> {
        let mut vendors: Vec<VendorFile> = vec![];
        let mut names: Vec<_> = Files::iter().collect();
        names.sort();
        for name in names {
            let file = Files::get(&name).ok_or_else(|| format!("{name} is missing"))?;
            let part: VendorFile =
                serde_json::from_slice(&file.data).map_err(|e| format!("library/{name}: {e}"))?;
            // A manufacturer may be split over several files, for example PLCs and panels.
            match vendors.iter_mut().find(|v| v.vendor.id == part.vendor.id) {
                Some(v) => v.families.extend(part.families),
                None => vendors.push(part),
            }
        }
        vendors.sort_by_key(|v| (v.vendor.id == "generic", v.vendor.name.to_lowercase()));

        let mut index = HashMap::new();
        for (v, vendor) in vendors.iter_mut().enumerate() {
            for (f, family) in vendor.families.iter_mut().enumerate() {
                use_available_driver(family);
                for (m, model) in family.models.iter().enumerate() {
                    if index.insert(model.id.clone(), (v, f, m)).is_some() {
                        return Err(format!("model {} exists twice", model.id));
                    }
                }
            }
        }
        let data = LibraryData { vendors };
        let json = serde_json::to_string(&data).map_err(|e| e.to_string())?;
        Ok(Self {
            etag: format!("\"{}-{}\"", json.len(), now_ms()),
            data,
            json,
            index,
        })
    }

    pub fn find(&self, model_id: &str) -> Option<(&Vendor, &Family, &Model)> {
        let &(v, f, m) = self.index.get(model_id)?;
        let vendor = &self.data.vendors[v];
        let family = &vendor.families[f];
        Some((&vendor.vendor, family, &family.models[m]))
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }
}

/// Families whose protocol has no driver yet are watched by checking their port.
fn use_available_driver(family: &mut Family) {
    let Some(wanted) = family.driver.as_deref() else {
        return;
    };
    if otc_drivers::by_id(wanted).is_some() {
        return;
    }
    let port = match wanted {
        "s7-web" => 443,
        "fins" => 9600,
        "cip" => 44818,
        "umas" => 502,
        "xgt" => 2004,
        "ftp" => 21,
        "vnc" => 5900,
        _ => family.protocols.iter().find_map(|p| p.port).unwrap_or(80),
    };
    family.driver = Some("tcp".into());
    family.driver_options = [("port".to_string(), port.to_string())].into();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_loads_and_is_consistent() {
        let lib = Library::load().unwrap();
        assert!(lib.find("generic.plc.compact").is_some());
        for v in &lib.data.vendors {
            for f in &v.families {
                assert!(f.id.starts_with(&format!("{}.", v.vendor.id)), "{}", f.id);
                for m in &f.models {
                    assert!(m.id.starts_with(&format!("{}.", f.id)), "{}", m.id);
                    assert!(m.size.width > 0.0 && m.size.height > 0.0, "{}", m.id);
                }
            }
        }
    }
}
