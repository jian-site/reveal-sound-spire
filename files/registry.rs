//! Windows registry read helpers for Reveal Sound Spire.

pub const APP_KEY: &str = "Software\\Reveal\\Reveal Sound Spire";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Reveal Sound Spire";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Reveal Sound Spire") },
        RegValue { name: "Version",     value: String::from("v3.8.12") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Reveal Sound Spire") },
        RegValue { name: "Publisher",       value: String::from("Reveal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Reveal Sound Spire\\uninstall.exe\"") },
    ]
}
