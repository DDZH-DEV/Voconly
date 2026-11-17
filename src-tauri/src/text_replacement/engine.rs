//! 文本替換執行引擎

use crate::text_replacement::config::{
    RuleMatchTestResult, TestReplacementResult, TextReplacementRule,
};
use regex::{Regex, RegexBuilder};

/// 已編譯的單條規則
enum CompiledRule {
    /// 普通純文本替換 (pattern, replacement, match_case)
    Literal {
        id: String,
        pattern: String,
        replacement: String,
        match_case: bool,
    },
    /// 正則表達式替換
    Regex {
        id: String,
        pattern: String,
        regex: Regex,
        replacement: String,
    },
}

/// 文本替換引擎
pub struct TextReplacementEngine {
    compiled_rules: Vec<CompiledRule>,
}

impl TextReplacementEngine {
    /// 從規則列表構造已編譯的替換引擎（過濾掉未啟用的規則）
    pub fn new(rules: &[TextReplacementRule]) -> Self {
        let mut compiled_rules = Vec::new();

        for rule in rules {
            if !rule.enabled || rule.pattern.is_empty() {
                continue;
            }

            if rule.is_regex {
                match RegexBuilder::new(&rule.pattern)
                    .case_insensitive(!rule.match_case)
                    .build()
                {
                    Ok(re) => {
                        compiled_rules.push(CompiledRule::Regex {
                            id: rule.id.clone(),
                            pattern: rule.pattern.clone(),
                            regex: re,
                            replacement: rule.replacement.clone(),
                        });
                    }
                    Err(err) => {
                        log::warn!(
                            "[TextReplacement] 正則表達式語法錯誤，跳過規則 (id={}, pattern={}): {}",
                            rule.id,
                            rule.pattern,
                            err
                        );
                    }
                }
            } else {
                compiled_rules.push(CompiledRule::Literal {
                    id: rule.id.clone(),
                    pattern: rule.pattern.clone(),
                    replacement: rule.replacement.clone(),
                    match_case: rule.match_case,
                });
            }
        }

        Self { compiled_rules }
    }

    /// 應用所有替換規則到目標文本
    pub fn apply(&self, text: &str) -> String {
        if self.compiled_rules.is_empty() || text.is_empty() {
            return text.to_string();
        }

        let mut current = text.to_string();

        for rule in &self.compiled_rules {
            match rule {
                CompiledRule::Literal {
                    pattern,
                    replacement,
                    match_case,
                    ..
                } => {
                    if *match_case {
                        if current.contains(pattern) {
                            current = current.replace(pattern, replacement);
                        }
                    } else {
                        current = replace_case_insensitive(&current, pattern, replacement);
                    }
                }
                CompiledRule::Regex {
                    regex, replacement, ..
                } => {
                    if regex.is_match(&current) {
                        current = regex.replace_all(&current, replacement.as_str()).into_owned();
                    }
                }
            }
        }

        current
    }

    /// 測試沙盒專用：執行替換並統計每條規則的命中次數
    pub fn test_apply(&self, text: &str) -> TestReplacementResult {
        let original_text = text.to_string();
        let mut current = text.to_string();
        let mut matched_rules = Vec::new();

        for rule in &self.compiled_rules {
            match rule {
                CompiledRule::Literal {
                    id,
                    pattern,
                    replacement,
                    match_case,
                } => {
                    let count = if *match_case {
                        count_occurrences(&current, pattern)
                    } else {
                        count_occurrences_case_insensitive(&current, pattern)
                    };

                    if count > 0 {
                        if *match_case {
                            current = current.replace(pattern, replacement);
                        } else {
                            current = replace_case_insensitive(&current, pattern, replacement);
                        }

                        matched_rules.push(RuleMatchTestResult {
                            rule_id: id.clone(),
                            pattern: pattern.clone(),
                            match_count: count,
                        });
                    }
                }
                CompiledRule::Regex {
                    id,
                    pattern,
                    regex,
                    replacement,
                } => {
                    let count = regex.find_iter(&current).count();
                    if count > 0 {
                        current = regex.replace_all(&current, replacement.as_str()).into_owned();
                        matched_rules.push(RuleMatchTestResult {
                            rule_id: id.clone(),
                            pattern: pattern.clone(),
                            match_count: count,
                        });
                    }
                }
            }
        }

        TestReplacementResult {
            original_text,
            replaced_text: current,
            matched_rules,
        }
    }
}

/// 大小寫不敏感的純文本替換
fn replace_case_insensitive(text: &str, pattern: &str, replacement: &str) -> String {
    if pattern.is_empty() || text.is_empty() {
        return text.to_string();
    }

    let pattern_lower = pattern.to_lowercase();
    let text_lower = text.to_lowercase();
    let pattern_len = pattern.chars().count();

    if !text_lower.contains(&pattern_lower) {
        return text.to_string();
    }

    let text_chars: Vec<char> = text.chars().collect();
    let lower_chars: Vec<char> = text_lower.chars().collect();
    let pattern_chars: Vec<char> = pattern_lower.chars().collect();

    let mut result = String::new();
    let mut i = 0;

    while i < text_chars.len() {
        if i + pattern_len <= text_chars.len()
            && lower_chars[i..i + pattern_len] == pattern_chars[..]
        {
            result.push_str(replacement);
            i += pattern_len;
        } else {
            result.push(text_chars[i]);
            i += 1;
        }
    }

    result
}

/// 統計大小寫敏感的出現次數
fn count_occurrences(text: &str, pattern: &str) -> usize {
    if pattern.is_empty() {
        return 0;
    }
    text.matches(pattern).count()
}

/// 統計大小寫不敏感的出現次數
fn count_occurrences_case_insensitive(text: &str, pattern: &str) -> usize {
    if pattern.is_empty() {
        return 0;
    }
    let text_lower = text.to_lowercase();
    let pattern_lower = pattern.to_lowercase();
    text_lower.matches(&pattern_lower).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_homophone_replacement() {
        let rules = vec![
            TextReplacementRule {
                id: "1".into(),
                enabled: true,
                pattern: "小志".into(),
                replacement: "小智".into(),
                is_regex: false,
                match_case: true,
                description: None,
            },
            TextReplacementRule {
                id: "2".into(),
                enabled: true,
                pattern: "微信".into(),
                replacement: "WeChat".into(),
                is_regex: false,
                match_case: true,
                description: None,
            },
        ];

        let engine = TextReplacementEngine::new(&rules);
        let res = engine.apply("今天小志用微信給我發了個消息，小志說明天見。");
        assert_eq!(res, "今天小智用WeChat給我發了個消息，小智說明天見。");
    }

    #[test]
    fn test_regex_with_capture_groups() {
        let rules = vec![TextReplacementRule {
            id: "1".into(),
            enabled: true,
            pattern: r"(\d+)個蘋果".into(),
            replacement: "$1隻蘋果".into(),
            is_regex: true,
            match_case: true,
            description: None,
        }];

        let engine = TextReplacementEngine::new(&rules);
        let res = engine.apply("我有3個蘋果，他有10個蘋果。");
        assert_eq!(res, "我有3隻蘋果，他有10隻蘋果。");
    }

    #[test]
    fn test_case_insensitive_literal() {
        let rules = vec![TextReplacementRule {
            id: "1".into(),
            enabled: true,
            pattern: "apple".into(),
            replacement: "蘋果".into(),
            is_regex: false,
            match_case: false,
            description: None,
        }];

        let engine = TextReplacementEngine::new(&rules);
        let res = engine.apply("I like Apple and apple.");
        assert_eq!(res, "I like 蘋果 and 蘋果.");
    }

    #[test]
    fn test_disabled_rule() {
        let rules = vec![TextReplacementRule {
            id: "1".into(),
            enabled: false,
            pattern: "小志".into(),
            replacement: "小智".into(),
            is_regex: false,
            match_case: true,
            description: None,
        }];

        let engine = TextReplacementEngine::new(&rules);
        let res = engine.apply("小志你好");
        assert_eq!(res, "小志你好");
    }

    #[test]
    fn test_invalid_regex_graceful() {
        let rules = vec![TextReplacementRule {
            id: "1".into(),
            enabled: true,
            pattern: "(abc".into(), // 非法正則：未閉合的括號
            replacement: "def".into(),
            is_regex: true,
            match_case: true,
            description: None,
        }];

        let engine = TextReplacementEngine::new(&rules);
        let res = engine.apply("測試 (abc 文字");
        assert_eq!(res, "測試 (abc 文字");
    }

    #[test]
    fn test_sandbox_apply() {
        let rules = vec![
            TextReplacementRule {
                id: "r1".into(),
                enabled: true,
                pattern: "小志".into(),
                replacement: "小智".into(),
                is_regex: false,
                match_case: true,
                description: None,
            },
            TextReplacementRule {
                id: "r2".into(),
                enabled: true,
                pattern: r"(\d+)點".into(),
                replacement: "$1:00".into(),
                is_regex: true,
                match_case: true,
                description: None,
            },
        ];

        let engine = TextReplacementEngine::new(&rules);
        let test_res = engine.test_apply("小志約我3點在小志家見面");
        assert_eq!(test_res.replaced_text, "小智約我3:00在小智家見面");
        assert_eq!(test_res.matched_rules.len(), 2);
        assert_eq!(test_res.matched_rules[0].rule_id, "r1");
        assert_eq!(test_res.matched_rules[0].match_count, 2);
        assert_eq!(test_res.matched_rules[1].rule_id, "r2");
        assert_eq!(test_res.matched_rules[1].match_count, 1);
    }
}

