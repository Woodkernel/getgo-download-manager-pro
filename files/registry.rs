//! Windows registry read helpers for Getgo Download Manager Pro.

pub const APP_KEY: &str = "Software\\Getgo\\Getgo Download Manager Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Getgo Download Manager Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Getgo Download Manager Pro") },
        RegValue { name: "Version",     value: String::from("v1.4.2") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Getgo Download Manager Pro") },
        RegValue { name: "Publisher",       value: String::from("Getgo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Getgo Download Manager Pro\\uninstall.exe\"") },
    ]
}
