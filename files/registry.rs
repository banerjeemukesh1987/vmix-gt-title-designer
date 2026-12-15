//! Windows registry read helpers for Vmix Gt Title Designer.

pub const APP_KEY: &str = "Software\\Vmix\\Vmix Gt Title Designer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vmix Gt Title Designer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vmix Gt Title Designer") },
        RegValue { name: "Version",     value: String::from("v3.8.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vmix Gt Title Designer") },
        RegValue { name: "Publisher",       value: String::from("Vmix") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vmix Gt Title Designer\\uninstall.exe\"") },
    ]
}
