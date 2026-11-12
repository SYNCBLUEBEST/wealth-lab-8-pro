//! Windows registry read helpers for Wealth Lab 8 Pro.

pub const APP_KEY: &str = "Software\\Wealth\\Wealth Lab 8 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Wealth Lab 8 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Wealth Lab 8 Pro") },
        RegValue { name: "Version",     value: String::from("v4.9.12") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Wealth Lab 8 Pro") },
        RegValue { name: "Publisher",       value: String::from("Wealth") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Wealth Lab 8 Pro\\uninstall.exe\"") },
    ]
}
