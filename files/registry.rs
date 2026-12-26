//! Windows registry read helpers for Ashampoo Droid Optimizer Pro.

pub const APP_KEY: &str = "Software\\Ashampoo\\Ashampoo Droid Optimizer Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ashampoo Droid Optimizer Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ashampoo Droid Optimizer Pro") },
        RegValue { name: "Version",     value: String::from("v1.0.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ashampoo Droid Optimizer Pro") },
        RegValue { name: "Publisher",       value: String::from("Ashampoo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ashampoo Droid Optimizer Pro\\uninstall.exe\"") },
    ]
}
