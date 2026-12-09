use ozone_protocol::Report;
use std::io;

/// Transporte de los 64 bytes USB. El adaptador añade el byte de ID si lo requiere.
pub trait Transport {
    fn send_feature(&mut self, report: &Report) -> io::Result<()>;
    fn read_feature(&mut self) -> io::Result<Report>;
}

#[cfg(windows)]
mod windows {
    use super::*;
    use hidapi::{HidApi, HidDevice, HidError};
    use ozone_protocol::{INTERFACE, PID, REPORT_LEN, VID};
    use std::ffi::CString;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct DeviceInfo {
        pub product: Option<String>,
        pub serial_number: Option<String>,
        path: CString,
    }

    pub fn find_keyboards() -> io::Result<Vec<DeviceInfo>> {
        let api = HidApi::new().map_err(hid_error)?;
        Ok(api
            .device_list()
            .filter(|device| {
                device.vendor_id() == VID
                    && device.product_id() == PID
                    && device.interface_number() == INTERFACE
                    && device.usage_page() == 0x01
                    && device.usage() == 0x06
            })
            .map(|device| DeviceInfo {
                product: device.product_string().map(str::to_owned),
                serial_number: device.serial_number().map(str::to_owned),
                path: device.path().to_owned(),
            })
            .collect())
    }

    pub struct WindowsHid(HidDevice);

    impl WindowsHid {
        pub fn open(device: &DeviceInfo) -> io::Result<Self> {
            let api = HidApi::new().map_err(hid_error)?;
            api.open_path(&device.path).map(Self).map_err(hid_error)
        }
    }

    impl Transport for WindowsHid {
        fn send_feature(&mut self, report: &Report) -> io::Result<()> {
            let mut buffer = [0; REPORT_LEN + 1];
            buffer[1..].copy_from_slice(report);
            self.0.send_feature_report(&buffer).map_err(hid_error)
        }

        fn read_feature(&mut self) -> io::Result<Report> {
            let mut buffer = [0; REPORT_LEN + 1];
            let size = self.0.get_feature_report(&mut buffer).map_err(hid_error)?;
            if size != buffer.len() || buffer[0] != 0 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Unexpected Feature report.",
                ));
            }
            let mut report = [0; REPORT_LEN];
            report.copy_from_slice(&buffer[1..]);
            Ok(report)
        }
    }

    fn hid_error(error: HidError) -> io::Error {
        io::Error::other(error.to_string())
    }
}

#[cfg(windows)]
pub use windows::{find_keyboards, DeviceInfo, WindowsHid};
