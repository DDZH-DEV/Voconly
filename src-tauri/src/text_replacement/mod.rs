//! 文本替換模塊

pub mod config;
pub mod engine;

pub use config::{
    RuleMatchTestResult, TestReplacementResult, TextReplacementConfig, TextReplacementRule,
};
pub use engine::TextReplacementEngine;

