//! Windows registry read helpers for Espressif Esptool.

pub const APP_KEY: &str = "Software\\Espressif\\Espressif Esptool";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Espressif Esptool";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Espressif Esptool") },
        RegValue { name: "Version",     value: String::from("v2.8.6") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Espressif Esptool") },
        RegValue { name: "Publisher",       value: String::from("Espressif") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Espressif Esptool\\uninstall.exe\"") },
    ]
}
