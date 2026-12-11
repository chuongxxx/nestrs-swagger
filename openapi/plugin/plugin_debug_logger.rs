//! Port map for upstream `lib/plugin/plugin-debug-logger.ts`.
#![allow(non_snake_case, dead_code)]

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluginDebugLogger {
    pub warnings: Vec<String>,
}

impl PluginDebugLogger {
    pub fn warn(&mut self, message: impl Into<String>) {
        self.warnings.push(message.into());
    }
}

pub fn pluginDebugLogger() -> PluginDebugLogger {
    PluginDebugLogger::default()
}
