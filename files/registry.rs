//! Windows registry read helpers for Nero Platinum.

pub const APP_KEY: &str = "Software\\Nero\\Nero Platinum";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nero Platinum";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nero Platinum") },
        RegValue { name: "Version",     value: String::from("v1.0.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nero Platinum") },
        RegValue { name: "Publisher",       value: String::from("Nero") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nero Platinum\\uninstall.exe\"") },
    ]
}
