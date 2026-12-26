//! Windows registry read helpers for Heavyocity Master Sessions.

pub const APP_KEY: &str = "Software\\Heavyocity\\Heavyocity Master Sessions";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Heavyocity Master Sessions";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Heavyocity Master Sessions") },
        RegValue { name: "Version",     value: String::from("v1.0.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Heavyocity Master Sessions") },
        RegValue { name: "Publisher",       value: String::from("Heavyocity") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Heavyocity Master Sessions\\uninstall.exe\"") },
    ]
}
