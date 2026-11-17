//! 文本替換配置數據結構

use serde::{Deserialize, Serialize};

/// 單條文本替換規則
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TextReplacementRule {
    /// 規則唯一 ID (UUID)
    pub id: String,
    /// 是否啟用該條規則
    pub enabled: bool,
    /// 匹配模式（普通文本 或 正則表達式）
    pub pattern: String,
    /// 替換目標文本（正則模式下支持 $1, $2 等捕獲組）
    pub replacement: String,
    /// 是否為正則表達式
    #[serde(default)]
    pub is_regex: bool,
    /// 是否區分大小寫
    #[serde(default)]
    pub match_case: bool,
    /// 備註說明
    #[serde(default)]
    pub description: Option<String>,
}

/// 文本替換全局配置
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TextReplacementConfig {
    /// 全局功能總開關
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// 規則列表（按向量順序自上而下優先匹配）
    #[serde(default)]
    pub rules: Vec<TextReplacementRule>,
}

fn default_true() -> bool {
    true
}

impl Default for TextReplacementConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            rules: Vec::new(),
        }
    }
}

/// 單條規則命中測試統計
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleMatchTestResult {
    pub rule_id: String,
    pub pattern: String,
    pub match_count: usize,
}

/// 測試沙盒返回結果
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestReplacementResult {
    pub original_text: String,
    pub replaced_text: String,
    pub matched_rules: Vec<RuleMatchTestResult>,
}

