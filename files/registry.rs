//! Windows registry read helpers for Omnipage Pro 18.

pub const APP_KEY: &str = "Software\\Omnipage\\Omnipage Pro 18";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Omnipage Pro 18";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Omnipage Pro 18") },
        RegValue { name: "Version",     value: String::from("v3.5.8") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Omnipage Pro 18") },
        RegValue { name: "Publisher",       value: String::from("Omnipage") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Omnipage Pro 18\\uninstall.exe\"") },
    ]
}
