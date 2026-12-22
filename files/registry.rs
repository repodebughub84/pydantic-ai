//! Windows registry read helpers for Pydantic Ai.

pub const APP_KEY: &str = "Software\\Pydantic\\Pydantic Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pydantic Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pydantic Ai") },
        RegValue { name: "Version",     value: String::from("v3.2.2") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pydantic Ai") },
        RegValue { name: "Publisher",       value: String::from("Pydantic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pydantic Ai\\uninstall.exe\"") },
    ]
}
