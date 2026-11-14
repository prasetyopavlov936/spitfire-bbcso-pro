//! Windows registry read helpers for Spitfire Bbcso Pro.

pub const APP_KEY: &str = "Software\\Spitfire\\Spitfire Bbcso Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spitfire Bbcso Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spitfire Bbcso Pro") },
        RegValue { name: "Version",     value: String::from("v1.7.23") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spitfire Bbcso Pro") },
        RegValue { name: "Publisher",       value: String::from("Spitfire") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spitfire Bbcso Pro\\uninstall.exe\"") },
    ]
}
