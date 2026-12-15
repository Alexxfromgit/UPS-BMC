//! "Start with Windows": a per-user `Run` registry value that launches the UI
//! minimised at sign-in. The UI then starts the collector. Changed only when
//! the user flips the switch in Settings, or ticks the option in the installer,
//! which writes the same value.

/// Registry value name (shared with the installer, `installer/ups-bmc.iss`).
#[cfg_attr(not(windows), allow(dead_code))] // autostart is Windows-only
pub const VALUE_NAME: &str = "UPS-BMC";

/// The command line registered for autostart.
#[must_use]
#[cfg_attr(not(windows), allow(dead_code))] // autostart is Windows-only
pub fn command_line(exe: &std::path::Path) -> String {
    format!("\"{}\" --minimized", exe.display())
}

#[cfg(windows)]
mod imp {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE};

    pub const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    /// Where Task Manager and Settings → Apps → Startup record that the user
    /// turned a `Run` entry off, without deleting it.
    pub const APPROVED_KEY: &str =
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

    /// The registry keys autostart uses (tests use private copies).
    #[derive(Debug, Clone, Copy)]
    pub struct Keys<'a> {
        pub run: &'a str,
        pub approved: &'a str,
    }

    const KEYS: Keys<'static> = Keys {
        run: RUN_KEY,
        approved: APPROVED_KEY,
    };

    pub fn supported() -> bool {
        true
    }

    fn not_found_is_ok(r: std::io::Result<()>) -> std::io::Result<()> {
        match r {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }

    /// True when the entry starts this executable (`command`) at sign-in: the
    /// `Run` value exists with that command line, and it isn't turned off in
    /// Task Manager. An entry for an old location of the program (e.g. a moved
    /// portable copy) doesn't count.
    pub fn is_enabled_at(keys: Keys<'_>, command: &str) -> bool {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let registered = hkcu
            .open_subkey_with_flags(keys.run, KEY_READ)
            .and_then(|k| k.get_value::<String, _>(super::VALUE_NAME))
            .is_ok_and(|v| v.trim().eq_ignore_ascii_case(command));
        // The first byte is even when enabled (2, 6) and odd when the user
        // turned the entry off (3, 7); no value means enabled.
        let turned_off = hkcu
            .open_subkey_with_flags(keys.approved, KEY_READ)
            .and_then(|k| k.get_raw_value(super::VALUE_NAME))
            .is_ok_and(|v| v.bytes.first().is_some_and(|b| b & 1 == 1));
        registered && !turned_off
    }

    pub fn set_enabled_at(keys: Keys<'_>, enabled: bool, command: &str) -> std::io::Result<()> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (run, _) = hkcu.create_subkey(keys.run)?;
        if enabled {
            run.set_value(super::VALUE_NAME, &command)?;
        } else {
            not_found_is_ok(run.delete_value(super::VALUE_NAME))?;
        }
        // Switching it on here also overrides an earlier "off" in Task
        // Manager; switching it off removes the entry altogether.
        match hkcu.open_subkey_with_flags(keys.approved, KEY_SET_VALUE) {
            Ok(approved) => not_found_is_ok(approved.delete_value(super::VALUE_NAME)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        }
    }

    fn current_command() -> std::io::Result<String> {
        Ok(super::command_line(&std::env::current_exe()?))
    }

    pub fn is_enabled() -> bool {
        current_command().is_ok_and(|c| is_enabled_at(KEYS, &c))
    }

    pub fn set_enabled(enabled: bool) -> std::io::Result<()> {
        set_enabled_at(KEYS, enabled, &current_command()?)
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn supported() -> bool {
        false
    }
    pub fn is_enabled() -> bool {
        false
    }
    pub fn set_enabled(_enabled: bool) -> std::io::Result<()> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "autostart is only implemented for Windows",
        ))
    }
}

pub use imp::{is_enabled, set_enabled, supported};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_the_executable_path() {
        let p = std::path::Path::new(r"C:\Users\me\AppData\Local\Programs\UPS-BMC\ups-bmc.exe");
        assert_eq!(
            command_line(p),
            r#""C:\Users\me\AppData\Local\Programs\UPS-BMC\ups-bmc.exe" --minimized"#
        );
    }

    /// Round trip under a private test key; the real `Run` key is never touched.
    #[cfg(windows)]
    #[test]
    fn registry_round_trip_on_a_test_key() {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;

        let root = format!(r"Software\UPS-BMC-tests\{}", std::process::id());
        let (run, approved) = (format!(r"{root}\run"), format!(r"{root}\approved"));
        let keys = imp::Keys {
            run: &run,
            approved: &approved,
        };
        let cmd = "\"C:\\x\\ups-bmc.exe\" --minimized";
        assert!(!imp::is_enabled_at(keys, cmd));
        imp::set_enabled_at(keys, true, cmd).unwrap();
        assert!(imp::is_enabled_at(keys, cmd));
        // An entry for another location of the program doesn't count.
        assert!(!imp::is_enabled_at(
            keys,
            "\"D:\\moved\\ups-bmc.exe\" --minimized"
        ));

        // Turned off in Task Manager: odd first byte in StartupApproved.
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (ap, _) = hkcu.create_subkey(&approved).unwrap();
        let flag = |b: u8| winreg::RegValue {
            bytes: [b, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0].to_vec().into(),
            vtype: winreg::enums::RegType::REG_BINARY,
        };
        ap.set_raw_value(super::VALUE_NAME, &flag(3)).unwrap();
        assert!(!imp::is_enabled_at(keys, cmd), "disabled in Task Manager");
        ap.set_raw_value(super::VALUE_NAME, &flag(2)).unwrap();
        assert!(
            imp::is_enabled_at(keys, cmd),
            "enabled again in Task Manager"
        );
        // Switching on here clears an earlier "off" from Task Manager.
        ap.set_raw_value(super::VALUE_NAME, &flag(3)).unwrap();
        imp::set_enabled_at(keys, true, cmd).unwrap();
        assert!(imp::is_enabled_at(keys, cmd));

        imp::set_enabled_at(keys, false, cmd).unwrap();
        assert!(!imp::is_enabled_at(keys, cmd));
        // Disabling twice is fine.
        imp::set_enabled_at(keys, false, cmd).unwrap();
        RegKey::predef(HKEY_CURRENT_USER)
            .delete_subkey_all(r"Software\UPS-BMC-tests")
            .unwrap();
    }
}
