//! Windows registry read helpers for Slideshow Video Maker.

pub const APP_KEY: &str = "Software\\Slideshow\\Slideshow Video Maker";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Slideshow Video Maker";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Slideshow Video Maker") },
        RegValue { name: "Version",     value: String::from("v4.4.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Slideshow Video Maker") },
        RegValue { name: "Publisher",       value: String::from("Slideshow") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Slideshow Video Maker\\uninstall.exe\"") },
    ]
}
