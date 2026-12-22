//! Windows registry read helpers for Gforce Minimonsta 2.

pub const APP_KEY: &str = "Software\\Gforce\\Gforce Minimonsta 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gforce Minimonsta 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gforce Minimonsta 2") },
        RegValue { name: "Version",     value: String::from("v1.6.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gforce Minimonsta 2") },
        RegValue { name: "Publisher",       value: String::from("Gforce") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gforce Minimonsta 2\\uninstall.exe\"") },
    ]
}
