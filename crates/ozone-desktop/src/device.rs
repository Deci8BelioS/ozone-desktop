use ozone_keyboard::{Error, Profile};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Backend {
    #[default]
    Hardware,
    Simulated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Lighting,
    Profile,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Connection {
    Checking,
    #[cfg(windows)]
    Connected(ozone_keyboard::DeviceInfo),
    Simulated,
    Missing,
    Multiple,
    #[cfg(not(windows))]
    Unavailable,
    Error(String),
}

impl Connection {
    pub fn ready(&self) -> bool {
        match self {
            #[cfg(windows)]
            Self::Connected(_) => true,
            Self::Simulated => true,
            _ => false,
        }
    }
}

pub enum Transfer {
    Acknowledged,
    PreviewValidated,
    NotReady(Connection),
    Error(Error),
}

impl Backend {
    pub fn detect(self) -> Connection {
        match self {
            Self::Simulated => Connection::Simulated,
            Self::Hardware => detect_hardware(),
        }
    }

    pub fn apply(self, profile: &Profile, scope: Scope, expected: &Connection) -> Transfer {
        match self {
            Self::Hardware => send(profile, scope, expected),
            Self::Simulated => match validate(profile, scope) {
                Ok(()) => Transfer::PreviewValidated,
                Err(error) => Transfer::Error(error),
            },
        }
    }
}

fn validate(profile: &Profile, scope: Scope) -> Result<(), Error> {
    profile.lighting.encode()?;
    if scope == Scope::Profile {
        profile.macros.encode()?;
        profile.keys.encode(profile.macros.0.len())?;
        let _ = profile.game_mode.encode();
    }
    Ok(())
}

#[cfg(windows)]
fn detect_hardware() -> Connection {
    match ozone_keyboard::find_keyboards() {
        Ok(devices) => match devices.as_slice() {
            [] => Connection::Missing,
            [device] => Connection::Connected(device.clone()),
            _ => Connection::Multiple,
        },
        Err(error) => Connection::Error(error.to_string()),
    }
}

#[cfg(not(windows))]
fn detect_hardware() -> Connection {
    Connection::Unavailable
}

#[cfg(windows)]
fn send(profile: &Profile, scope: Scope, expected: &Connection) -> Transfer {
    let devices = match ozone_keyboard::find_keyboards() {
        Ok(devices) => devices,
        Err(error) => return Transfer::Error(error.into()),
    };
    let [device] = devices.as_slice() else {
        return Transfer::NotReady(if devices.is_empty() {
            Connection::Missing
        } else {
            Connection::Multiple
        });
    };
    if expected != &Connection::Connected(device.clone()) {
        return Transfer::NotReady(Connection::Connected(device.clone()));
    }
    let result = ozone_keyboard::Keyboard::open(device).and_then(|mut keyboard| match scope {
        Scope::Lighting => keyboard.write_lighting(&profile.lighting),
        Scope::Profile => keyboard.apply_profile(profile),
    });
    match result {
        Ok(()) => Transfer::Acknowledged,
        Err(error) => Transfer::Error(error),
    }
}

#[cfg(not(windows))]
fn send(_: &Profile, _: Scope, _: &Connection) -> Transfer {
    Transfer::NotReady(Connection::Unavailable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_validates_without_claiming_device_acknowledgment() {
        assert_eq!(Backend::Simulated.detect(), Connection::Simulated);
        assert!(matches!(
            Backend::Simulated.apply(&Profile::default(), Scope::Profile, &Connection::Simulated),
            Transfer::PreviewValidated
        ));
        let mut profile = Profile::default();
        profile
            .lighting
            .effect_mut(ozone_keyboard::Effect::Static)
            .brightness = 17;
        assert!(matches!(
            Backend::Simulated.apply(&profile, Scope::Lighting, &Connection::Simulated),
            Transfer::Error(_)
        ));
    }
}
