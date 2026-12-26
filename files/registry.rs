//! Windows registry read helpers for Fl Studio 21 Signature Bundle.

pub const APP_KEY: &str = "Software\\Fl\\Fl Studio 21 Signature Bundle";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fl Studio 21 Signature Bundle";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fl Studio 21 Signature Bundle") },
        RegValue { name: "Version",     value: String::from("v1.5.25") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fl Studio 21 Signature Bundle") },
        RegValue { name: "Publisher",       value: String::from("Fl") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fl Studio 21 Signature Bundle\\uninstall.exe\"") },
    ]
}
