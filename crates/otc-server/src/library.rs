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

    /// Whether a device of this model runs a safety program, which nobody may overwrite.
    pub fn is_failsafe(&self, model_id: &str) -> bool {
        self.find(model_id)
            .is_some_and(|(_, family, model)| family.is_failsafe(model))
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
    family
        .other_drivers
        .retain(|o| otc_drivers::by_id(&o.driver).is_some());
    let Some(wanted) = family.driver.as_deref() else {
        return;
    };
    if otc_drivers::by_id(wanted).is_some() {
        return;
    }
    let port = match wanted {
        "vnc" => 5900,
        _ => family.protocols.iter().find_map(|p| p.port).unwrap_or(80),
    };
    family.driver = Some("tcp".into());
    family.driver_options = [("port".to_string(), port.to_string())].into();
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use otc_core::{DriverError, Endpoint};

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

    #[test]
    fn controllers_with_a_safety_program_are_known() {
        let lib = Library::load().unwrap();
        for id in [
            "siemens.s7-1500.cpu-1516f-3",
            "siemens.s7-1200.cpu-1214fc",
            "siemens.s7-400.cpu-414-5h",
            "schneider.m580.bmep584040s",
            "mitsubishi.iq-r.r16sfcpu-set",
            "rockwell.guardlogix.5580",
            "abb.ac500-s.sm560-s",
        ] {
            assert!(lib.find(id).is_some() && lib.is_failsafe(id), "{id}");
        }
        for id in ["siemens.s7-1500.cpu-1516-3", "generic.plc.compact", "gone"] {
            assert!(!lib.is_failsafe(id), "{id}");
        }
    }

    #[test]
    fn families_give_their_driver_what_it_needs() {
        let lib = Library::load().unwrap();
        for f in lib.data.vendors.iter().flat_map(|v| &v.families) {
            let first = f.driver.as_ref().map(|d| (d, &f.driver_options));
            let others = f
                .other_drivers
                .iter()
                .map(|o| (&o.driver, &o.driver_options));
            for (id, given) in first.into_iter().chain(others) {
                let Some(driver) = otc_drivers::by_id(id) else {
                    continue;
                };
                let options = driver.info().options;
                for key in given.keys() {
                    let known = key == "port" || options.iter().any(|o| o.key == *key);
                    assert!(known, "{}: {id} has no option {key}", f.id);
                }
                // Without these the driver cannot tell which protocol to speak.
                for key in ["series", "family"] {
                    let asked = options.iter().any(|o| o.key == key);
                    assert!(!asked || given.contains_key(key), "{}: {key}", f.id);
                }
            }
        }
    }

    /// Nobody answers here, so an address that the driver refuses is the only other error.
    #[tokio::test]
    async fn drivers_can_read_the_terminals_of_their_models() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move { while listener.accept().await.is_ok() {} });

        let lib = Library::load().unwrap();
        for f in lib.data.vendors.iter().flat_map(|v| &v.families) {
            let models = f.models.iter().filter(|m| !m.io.is_empty());
            for m in models {
                let driver = f.driver.as_deref().and_then(otc_drivers::by_id);
                let driver = driver.unwrap_or_else(|| panic!("{} has no driver", m.id));
                let mut ep = Endpoint::new("127.0.0.1");
                ep.port = Some(port);
                ep.timeout = Duration::from_millis(50);
                ep.options = f.driver_options.clone();
                let error = driver.read_io(&ep, &m.io).await.unwrap_err();
                let refused = matches!(
                    error,
                    DriverError::Precondition(_) | DriverError::Unsupported(_)
                );
                assert!(!refused, "{}: {error}", m.id);
            }
        }
    }
}
