//! Windows registry read helpers for Agentgpt.

pub const APP_KEY: &str = "Software\\Agentgpt\\Agentgpt";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Agentgpt";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Agentgpt") },
        RegValue { name: "Version",     value: String::from("v4.4.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Agentgpt") },
        RegValue { name: "Publisher",       value: String::from("Agentgpt") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Agentgpt\\uninstall.exe\"") },
    ]
}
