//! Windows registry read helpers for Spitfire Audio Bbcso Core.

pub const APP_KEY: &str = "Software\\Spitfire\\Spitfire Audio Bbcso Core";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spitfire Audio Bbcso Core";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spitfire Audio Bbcso Core") },
        RegValue { name: "Version",     value: String::from("v1.3.16") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spitfire Audio Bbcso Core") },
        RegValue { name: "Publisher",       value: String::from("Spitfire") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spitfire Audio Bbcso Core\\uninstall.exe\"") },
    ]
}
