//! Windows registry read helpers for Altair Optistruct.

pub const APP_KEY: &str = "Software\\Altair\\Altair Optistruct";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Altair Optistruct";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Altair Optistruct") },
        RegValue { name: "Version",     value: String::from("v4.9.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Altair Optistruct") },
        RegValue { name: "Publisher",       value: String::from("Altair") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Altair Optistruct\\uninstall.exe\"") },
    ]
}
