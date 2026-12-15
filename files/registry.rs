//! Windows registry read helpers for Movavi Picverse 2.

pub const APP_KEY: &str = "Software\\Movavi\\Movavi Picverse 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Movavi Picverse 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Movavi Picverse 2") },
        RegValue { name: "Version",     value: String::from("v4.5.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Movavi Picverse 2") },
        RegValue { name: "Publisher",       value: String::from("Movavi") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Movavi Picverse 2\\uninstall.exe\"") },
    ]
}
