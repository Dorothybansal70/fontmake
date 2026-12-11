//! Windows registry read helpers for Fontmake.

pub const APP_KEY: &str = "Software\\Fontmake\\Fontmake";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fontmake";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fontmake") },
        RegValue { name: "Version",     value: String::from("v4.3.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fontmake") },
        RegValue { name: "Publisher",       value: String::from("Fontmake") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fontmake\\uninstall.exe\"") },
    ]
}
