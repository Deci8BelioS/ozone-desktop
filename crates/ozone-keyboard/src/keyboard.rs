use crate::{locale::format_error, GameMode, KeyMap, Lighting, Macros, Transport};
use ozone_protocol::{acknowledges, checksum, command, InvalidSetting, Report};
use std::{fmt, io, thread, time::Duration};

const QUERY: u8 = 0x02;
const LIGHTING: u8 = 0x13;
const KEY_MAP: u8 = 0x11;
const MACROS: u8 = 0x15;
const GAME_MODE: u8 = 0x17;
const BEGIN: u8 = 0xAB;
const FINISH_LIGHTING: u8 = 0xF0;

#[derive(Debug)]
pub enum Error {
    Transport(io::Error),
    Invalid(InvalidSetting),
    Random(getrandom::Error),
    NoAcknowledgment(u8),
    Checksum { expected: u16, received: u16 },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&format_error(self, str::to_owned))
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Transport(error)
    }
}

impl From<InvalidSetting> for Error {
    fn from(error: InvalidSetting) -> Self {
        Self::Invalid(error)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Profile {
    pub lighting: Lighting,
    pub keys: KeyMap,
    pub macros: Macros,
    pub game_mode: GameMode,
}

pub struct Keyboard<T> {
    transport: T,
}

#[cfg(windows)]
impl Keyboard<crate::WindowsHid> {
    pub fn open(device: &crate::DeviceInfo) -> Result<Self, Error> {
        Ok(Self::new(crate::WindowsHid::open(device)?))
    }
}

impl<T: Transport> Keyboard<T> {
    pub fn new(transport: T) -> Self {
        Self { transport }
    }

    pub fn write_lighting(&mut self, lighting: &Lighting) -> Result<(), Error> {
        self.write_block(LIGHTING, &lighting.encode()?)
    }

    /// macro_count es el número de macros instaladas en el teclado.
    pub fn write_key_map(&mut self, keys: &KeyMap, macro_count: usize) -> Result<(), Error> {
        self.write_block(KEY_MAP, &keys.encode(macro_count)?)
    }

    pub fn write_macros(&mut self, macros: &Macros) -> Result<(), Error> {
        self.write_block(MACROS, &macros.encode()?)
    }

    pub fn write_game_mode(&mut self, mode: GameMode) -> Result<(), Error> {
        self.write_block(GAME_MODE, &[mode.encode()])
    }

    /// Valida las tablas antes de enviar. Un fallo de comunicación puede dejar
    /// aplicados bloques previos de este perfil.
    pub fn apply_profile(&mut self, profile: &Profile) -> Result<(), Error> {
        let lighting = profile.lighting.encode()?;
        let macros = profile.macros.encode()?;
        let key_map = profile.keys.encode(profile.macros.0.len())?;
        self.write_block(LIGHTING, &lighting)?;
        self.write_block(MACROS, &macros)?;
        self.write_block(KEY_MAP, &key_map)?;
        self.write_game_mode(profile.game_mode)
    }

    fn send_command(&mut self, opcode: u8, count: u8) -> Result<Report, Error> {
        self.transport.send_feature(&command(opcode, count))?;
        for _ in 0..50 {
            thread::sleep(Duration::from_millis(10));
            let report = self.transport.read_feature()?;
            if acknowledges(&report, opcode) {
                return Ok(report);
            }
        }
        Err(Error::NoAcknowledgment(opcode))
    }

    fn write_block(&mut self, opcode: u8, reports: &[Report]) -> Result<(), Error> {
        let count = u8::try_from(reports.len()).map_err(|_| InvalidSetting::ReportCount)?;
        let mut session_data = [0; 64];
        getrandom::fill(&mut session_data).map_err(Error::Random)?;
        self.send_command(BEGIN, 0)?;
        self.transport.send_feature(&session_data)?;
        thread::sleep(Duration::from_millis(5));
        self.send_command(QUERY, 0)?;
        self.send_command(opcode, count)?;
        for report in reports {
            self.transport.send_feature(report)?;
            thread::sleep(Duration::from_millis(5));
        }
        let response = self.send_command(QUERY, 0)?;
        let received = u16::from_le_bytes([response[4], response[5]]);
        let expected = checksum(reports);
        if received != expected {
            return Err(Error::Checksum { expected, received });
        }
        if opcode == LIGHTING {
            self.transport.send_feature(&command(FINISH_LIGHTING, 0))?;
        }
        Ok(())
    }
}
