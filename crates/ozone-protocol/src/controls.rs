use crate::{packets, InvalidSetting, Report, REPORT_LEN};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u8)]
pub enum MouseButton {
    Left = 1,
    Right = 2,
    Middle = 4,
    Back = 8,
    Forward = 16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MacroMode {
    Once,
    Repeat(u8),
    Toggle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum KeyAction {
    Default,
    Disabled,
    Key(u8),
    Shortcut {
        first: u8,
        second: Option<u8>,
        third: Option<u8>,
    },
    Media(u16),
    Mouse(MouseButton),
    WheelUp,
    WheelDown,
    Macro {
        slot: u8,
        mode: MacroMode,
    },
}

impl KeyAction {
    fn encode(self, macro_count: usize) -> Result<[u8; 4], InvalidSetting> {
        Ok(match self {
            Self::Default => [0; 4],
            Self::Disabled => [0x05, 0x03, 0, 0],
            Self::Key(usage) => [0x02, 0, usage, 0],
            Self::Shortcut {
                first,
                second,
                third,
            } => [0x07, first, second.unwrap_or(0), third.unwrap_or(0)],
            Self::Media(usage) => {
                let [low, high] = usage.to_le_bytes();
                [0x03, low, high, 0]
            }
            Self::Mouse(button) => [0x01, 0x01, button as u8, 0],
            Self::WheelUp => [0x01, 0x03, 0x01, 0],
            Self::WheelDown => [0x01, 0x03, 0xFF, 0],
            Self::Macro { slot, mode } => {
                if usize::from(slot) >= macro_count || slot >= 100 {
                    return Err(InvalidSetting::MissingMacro);
                }
                let (mode, count) = match mode {
                    MacroMode::Once => (0, 0),
                    MacroMode::Repeat(count) => (1, count),
                    MacroMode::Toggle => (2, 0),
                };
                [0x06, slot, mode, count]
            }
        })
    }
}

const KEY_SLOTS: usize = 159;

#[derive(Debug, Clone)]
pub struct KeyMap([KeyAction; KEY_SLOTS]);

impl Default for KeyMap {
    fn default() -> Self {
        Self([KeyAction::Default; KEY_SLOTS])
    }
}

impl KeyMap {
    pub fn set(&mut self, index: usize, action: KeyAction) -> Result<(), InvalidSetting> {
        *self.0.get_mut(index).ok_or(InvalidSetting::KeyIndex)? = action;
        Ok(())
    }

    pub fn encode(&self, macro_count: usize) -> Result<Vec<Report>, InvalidSetting> {
        let mut table = [0; 640];
        for (slot, &action) in table.as_chunks_mut::<4>().0.iter_mut().zip(&self.0) {
            slot.copy_from_slice(&action.encode(macro_count)?);
        }
        table[638..].copy_from_slice(&[0xAA, 0x55]);
        Ok(packets(&table).collect())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MacroEvent {
    Key { usage: u8, pressed: bool },
    Mouse { button: MouseButton, pressed: bool },
    DelayMs(u32),
}

impl MacroEvent {
    fn encode(self) -> Result<u32, InvalidSetting> {
        Ok(match self {
            Self::Key { usage, pressed } => Self::action(0x30, usage, pressed),
            Self::Mouse { button, pressed } => Self::action(0x10, button as u8, pressed),
            Self::DelayMs(ms) if ms <= 0xFF_FFFF => 0x5000_0000 | ms,
            Self::DelayMs(_) => return Err(InvalidSetting::MacroDelay),
        })
    }

    fn action(kind: u8, usage: u8, pressed: bool) -> u32 {
        let kind = kind | if pressed { 0x80 } else { 0 };
        (u32::from(kind) << 24) | (u32::from(usage) << 16)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Macros(pub Vec<Vec<MacroEvent>>);

impl Macros {
    pub fn encode(&self) -> Result<Vec<Report>, InvalidSetting> {
        if self.0.len() > 100 {
            return Err(InvalidSetting::MacroSlots);
        }
        let mut table = vec![0; 400];
        for (slot, events) in self.0.iter().enumerate() {
            let count = u16::try_from(events.len()).map_err(|_| InvalidSetting::MacroEvents)?;
            if table.len() + 8 + events.len() * 4 > 254 * REPORT_LEN {
                return Err(InvalidSetting::ReportCount);
            }
            let offset = (table.len() as u32).to_le_bytes();
            table[slot * 4..slot * 4 + 4].copy_from_slice(&offset);
            table.extend_from_slice(&count.to_le_bytes());
            table.extend_from_slice(&[0; 6]);
            for event in events {
                table.extend_from_slice(&event.encode()?.to_le_bytes());
            }
        }
        let size = (table.len().div_ceil(REPORT_LEN) + 1) * REPORT_LEN;
        table.resize(size, 0);
        table[size - 2..].copy_from_slice(&[0xAA, 0x55]);
        Ok(packets(&table).collect())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GameMode {
    pub enabled: bool,
    pub block_alt_tab: bool,
    pub block_alt_f4: bool,
    pub block_windows: bool,
}

impl GameMode {
    pub fn encode(self) -> Report {
        let mut report = [0; REPORT_LEN];
        report[..5].copy_from_slice(&[
            0x0A,
            u8::from(self.enabled),
            u8::from(self.block_alt_tab),
            u8::from(self.block_alt_f4),
            u8::from(self.block_windows),
        ]);
        report[62..].copy_from_slice(&[0xAA, 0x55]);
        report
    }
}
