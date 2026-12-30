use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Capability, Evidence, IoRange, Text};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DeviceClass {
    Plc,
    SafetyPlc,
    Motion,
    SmartRelay,
    Hmi,
    Ipc,
    Gateway,
    RemoteIo,
    /// ESP and other boards that run one program without an operating system.
    Microcontroller,
    Sensor,
    /// Raspberry Pi and other boards with an operating system.
    SingleBoard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Lifecycle {
    Active,
    Legacy,
    Discontinued,
    Unknown,
}

/// A manufacturer file `library/<vendor>.json`.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VendorFile {
    pub vendor: Vendor,
    pub families: Vec<Family>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Vendor {
    pub id: String,
    pub name: String,
    /// Only for the stand-ins, which have a word in place of a brand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name_en: Option<String>,
    pub country: Text,
    #[serde(default)]
    pub former_names: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Family {
    pub id: String,
    pub name: String,
    /// Only where `name` holds Turkish words and not just a type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name_en: Option<String>,
    pub class: DeviceClass,
    pub lifecycle: Lifecycle,
    pub summary: Text,
    /// Engineering software, newest first.
    pub tools: Vec<String>,
    pub languages: Vec<String>,
    pub protocols: Vec<ProtocolUse>,
    /// Driver id used by default; empty means reachability checks only.
    #[serde(default)]
    pub driver: Option<String>,
    /// Pre-filled connection options, such as `slot` for a rack CPU.
    #[serde(default)]
    pub driver_options: BTreeMap<String, String>,
    /// Further ways to connect, which need something that not every device has.
    #[serde(default)]
    pub other_drivers: Vec<OtherDriver>,
    pub capabilities: Vec<Capability>,
    /// File extensions of native projects, without the dot.
    #[serde(default)]
    pub project_files: Vec<String>,
    #[serde(default)]
    pub screen: Option<ScreenAccess>,
    #[serde(default)]
    pub sources: Vec<Source>,
    pub models: Vec<Model>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OtherDriver {
    pub driver: String,
    #[serde(default)]
    pub driver_options: BTreeMap<String, String>,
    /// What it takes and what one gets for it.
    pub when: Text,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProtocolUse {
    pub name: String,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub note: Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ScreenMethod {
    Vnc,
    Web,
    VendorTool,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ScreenAccess {
    pub method: ScreenMethod,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub max_clients: Option<u8>,
    pub evidence: Evidence,
    /// Ways to switch it on, the easiest first.
    #[serde(default)]
    pub setup: Vec<ScreenSetup>,
    /// Rules for its passwords.
    #[serde(default)]
    pub password: Text,
    /// Licence or option it needs.
    #[serde(default)]
    pub licence: Text,
    #[serde(default)]
    pub note: Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SetupPlace {
    Panel,
    /// In the engineering software, followed by a download.
    Project,
    Computer,
}

/// Steps that switch on remote access to a screen.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ScreenSetup {
    pub place: SetupPlace,
    pub title: Text,
    pub steps: Vec<Text>,
    pub evidence: Evidence,
    /// Web address of the document with these steps.
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Source {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Model {
    /// Unique across the whole library, such as `siemens.s7-1500.cpu-1516-3`.
    pub id: String,
    pub name: String,
    /// Only where `name` holds Turkish words and not just a type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name_en: Option<String>,
    #[serde(default)]
    pub order_code: Option<String>,
    pub size: Size,
    #[serde(default)]
    pub screen: Option<ScreenSize>,
    #[serde(default)]
    pub ports: Vec<Port>,
    #[serde(default)]
    pub digital_inputs: Option<u16>,
    #[serde(default)]
    pub digital_outputs: Option<u16>,
    #[serde(default)]
    pub supply: Option<String>,
    /// Processor or controller of a board, such as `ESP32-S3`.
    #[serde(default)]
    pub chip: Option<String>,
    #[serde(default)]
    pub memory: Option<String>,
    #[serde(default)]
    pub radio: Option<String>,
    /// Pin headers and terminals whose assignment is documented.
    #[serde(default)]
    pub pins: Vec<PinRow>,
    /// Built-in inputs and outputs at their factory addresses, for the live view.
    #[serde(default)]
    pub io: Vec<IoRange>,
    /// Runs a safety program beside the normal one, such as an F-CPU. Nothing may be written
    /// to it, see [`Family::is_failsafe`].
    #[serde(default)]
    pub failsafe: bool,
    pub drawing: Drawing,
    #[serde(default)]
    pub note: Text,
}

impl Family {
    /// People rely on the safety program with their lives. OTCenter never writes to these.
    pub fn is_failsafe(&self, model: &Model) -> bool {
        model.failsafe || self.class == DeviceClass::SafetyPlc
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PinRow {
    /// Name on the board, such as `J1` or `GPIO`.
    pub id: String,
    pub pins: Vec<Pin>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Pin {
    pub number: u16,
    /// As printed next to it.
    pub name: String,
    pub kind: PinKind,
    /// Address in a live report, such as `GPIO4`. Empty when there is nothing to read.
    #[serde(default)]
    pub address: Option<String>,
    /// Other uses, in the wording of the data sheet.
    #[serde(default)]
    pub functions: Vec<String>,
    #[serde(default)]
    pub caution: Option<PinCaution>,
    /// Centre on the drawing in millimetres; templates with a housing place their terminals themselves.
    #[serde(default)]
    pub x: Option<f32>,
    #[serde(default)]
    pub y: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PinKind {
    Signal,
    Power,
    Ground,
    /// Reset, enable and similar contacts of the board itself.
    Control,
    Unused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PinCaution {
    /// Its level at power-up decides how the chip starts.
    Boot,
    InputOnly,
    /// Wired to the memory or another part of the board.
    Reserved,
}

/// Front view in millimetres.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Size {
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub depth: Option<f32>,
    /// `false` when no data sheet confirmed the numbers; the UI says "approximate".
    pub confirmed: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ScreenSize {
    pub inches: f32,
    #[serde(default)]
    pub px_width: Option<u16>,
    #[serde(default)]
    pub px_height: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Port {
    /// `ethernet`, `rs232`, `rs485`, `rs422`, `usb_a`, `usb_b`, `usb_c`, `sd`, `micro_sd`, `can`, `profibus`.
    pub kind: String,
    pub count: u8,
    #[serde(default)]
    pub label: String,
}

/// Which hand-made template draws the model, and its parameters.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Drawing {
    pub template: String,
    #[serde(default)]
    pub params: BTreeMap<String, serde_json::Value>,
}
