//! API para configurar el Ozone Battle Royale.
//!
//! Construir un perfil o abrir el teclado no envía informes. Los métodos
//! `write_*` y `apply_profile` envían cambios que pueden persistir en el dispositivo.

mod keyboard;
mod locale;
mod transport;

pub use keyboard::{Error, Keyboard, Profile};
pub use locale::{Language, Languages, Text};
pub use ozone_protocol::{
    Direction, Effect, EffectSettings, GameMode, InvalidSetting, KeyAction, KeyMap, Lighting,
    MacroEvent, MacroMode, Macros, MouseButton, Report, Rgb, INTERFACE, LED_SLOTS, PID, VID,
};
pub use transport::Transport;
#[cfg(windows)]
pub use transport::{find_keyboards, DeviceInfo, WindowsHid};
