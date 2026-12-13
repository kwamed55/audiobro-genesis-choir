//! Windows registry read helpers for Audiobro Genesis Choir.

pub const APP_KEY: &str = "Software\\Audiobro\\Audiobro Genesis Choir";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Audiobro Genesis Choir";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Audiobro Genesis Choir") },
        RegValue { name: "Version",     value: String::from("v1.1.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Audiobro Genesis Choir") },
        RegValue { name: "Publisher",       value: String::from("Audiobro") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Audiobro Genesis Choir\\uninstall.exe\"") },
    ]
}
