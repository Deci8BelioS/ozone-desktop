//! Codificación de informes USB del Ozone sin acceso al dispositivo.

mod controls;
mod lighting;

pub use controls::{GameMode, KeyAction, KeyMap, MacroEvent, MacroMode, Macros, MouseButton};
pub use lighting::{Direction, Effect, EffectSettings, Lighting, LED_SLOTS};

pub const VID: u16 = 0x0C45;
pub const PID: u16 = 0x8006;
pub const INTERFACE: i32 = 0;
pub const REPORT_LEN: usize = 64;
pub type Report = [u8; REPORT_LEN];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}
impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidSetting {
    EffectLevel,
    LedIndex,
    KeyIndex,
    MissingMacro,
    MacroDelay,
    MacroSlots,
    MacroEvents,
    ReportCount,
}

impl std::fmt::Display for InvalidSetting {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::EffectLevel => "Brightness and speed must be between 0 and 16.",
            Self::LedIndex => "LED index out of range.",
            Self::KeyIndex => "Key index out of range.",
            Self::MissingMacro => "The key mapping refers to a missing macro.",
            Self::MacroDelay => "The delay exceeds the protocol limit.",
            Self::MacroSlots => "The protocol supports up to 100 macros.",
            Self::MacroEvents => "Too many events in a macro.",
            Self::ReportCount => "The block exceeds 255 reports.",
        })
    }
}

impl std::error::Error for InvalidSetting {}

pub fn command(opcode: u8, count: u8) -> Report {
    let mut report = [0; REPORT_LEN];
    report[0] = 0x04;
    report[1] = opcode;
    report[8] = count;
    report
}

pub fn acknowledges(report: &Report, opcode: u8) -> bool {
    report[..4] == [0x04, opcode, 0x00, 0x01]
}

pub fn checksum(reports: &[Report]) -> u16 {
    reports
        .iter()
        .flatten()
        .fold(0u16, |sum, &byte| sum.wrapping_add(u16::from(byte)))
}

fn packets(table: &[u8]) -> impl Iterator<Item = Report> + '_ {
    table.as_chunks::<REPORT_LEN>().0.iter().copied()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rgb_value() {
        assert_eq!(Rgb::new(255, 0, 0).r, 255);
    }
}
