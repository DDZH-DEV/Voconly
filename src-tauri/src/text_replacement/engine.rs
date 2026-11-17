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
                    current = replace_literal(&current, pattern, replacement, *match_case);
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
                    let before = current.clone();
                    current = replace_literal(&current, pattern, replacement, *match_case);
                    let count = if before == current {
                        0
                    } else if *match_case {
                        count_occurrences_outside_replacement(&before, pattern, replacement, true)
                    } else {
                        count_occurrences_outside_replacement(&before, pattern, replacement, false)
                    };

                    if count > 0 {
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

/// 純文本替換：若 replacement 自身含有 pattern（如 p4 → sila-p4c5-62），
/// 跳過已是完整 replacement 片段內的二次匹配，避免 ASR+LLM 兩次套用時連環膨脹。
fn replace_literal(text: &str, pattern: &str, replacement: &str, match_case: bool) -> String {
    if pattern.is_empty() || text.is_empty() {
        return text.to_string();
    }

    let text_chars: Vec<char> = text.chars().collect();
    let pattern_chars: Vec<char> = if match_case {
        pattern.chars().collect()
    } else {
        pattern.to_lowercase().chars().collect()
    };
    let compare_chars: Vec<char> = if match_case {
        text_chars.clone()
    } else {
        text.to_lowercase().chars().collect()
    };
    let pattern_len = pattern_chars.len();
    if pattern_len == 0 || compare_chars.len() < pattern_len {
        return text.to_string();
    }

    let replacement_contains_pattern = if match_case {
        replacement.contains(pattern)
    } else {
        replacement
            .to_lowercase()
            .contains(&pattern.to_lowercase())
    };

    let protected = if replacement_contains_pattern {
        let replacement_chars: Vec<char> = if match_case {
            replacement.chars().collect()
        } else {
            replacement.to_lowercase().chars().collect()
        };
        find_ranges(&compare_chars, &replacement_chars)
    } else {
        Vec::new()
    };

    let mut result = String::new();
    let mut i = 0;
    while i < text_chars.len() {
        let matches = i + pattern_len <= compare_chars.len()
            && compare_chars[i..i + pattern_len] == pattern_chars[..];
        let inside_protected = matches
            && protected
                .iter()
                .any(|&(start, end)| i >= start && i + pattern_len <= end);

        if matches && !inside_protected {
            result.push_str(replacement);
            i += pattern_len;
        } else {
            result.push(text_chars[i]);
            i += 1;
        }
    }

    result
}

/// 在字符序列中查找 needle 的所有非重疊區間 [start, end)
fn find_ranges(haystack: &[char], needle: &[char]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    if needle.is_empty() || haystack.len() < needle.len() {
        return ranges;
    }
    let mut i = 0;
    while i + needle.len() <= haystack.len() {
        if haystack[i..i + needle.len()] == needle[..] {
            ranges.push((i, i + needle.len()));
            i += needle.len();
        } else {
            i += 1;
        }
    }
    ranges
}

/// 統計「不在已有 replacement 片段內」的 pattern 出現次數（沙盒用）
fn count_occurrences_outside_replacement(
    text: &str,
    pattern: &str,
    replacement: &str,
    match_case: bool,
) -> usize {
    if pattern.is_empty() {
        return 0;
    }

    let compare: Vec<char> = if match_case {
        text.chars().collect()
    } else {
        text.to_lowercase().chars().collect()
    };
    let pattern_chars: Vec<char> = if match_case {
        pattern.chars().collect()
    } else {
        pattern.to_lowercase().chars().collect()
    };
    let replacement_chars: Vec<char> = if match_case {
        replacement.chars().collect()
    } else {
        replacement.to_lowercase().chars().collect()
    };

    let protected = if if match_case {
        replacement.contains(pattern)
    } else {
        replacement
            .to_lowercase()
            .contains(&pattern.to_lowercase())
    } {
        find_ranges(&compare, &replacement_chars)
    } else {
        Vec::new()
    };

    let mut count = 0;
    let mut i = 0;
    while i + pattern_chars.len() <= compare.len() {
        if compare[i..i + pattern_chars.len()] == pattern_chars[..] {
            let inside = protected
                .iter()
                .any(|&(start, end)| i >= start && i + pattern_chars.len() <= end);
            if !inside {
                count += 1;
            }
            i += pattern_chars.len();
        } else {
            i += 1;
        }
    }
    count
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

    #[test]
    fn test_no_cascade_when_replacement_contains_pattern() {
        let rules = vec![TextReplacementRule {
            id: "p4".into(),
            enabled: true,
            pattern: "p4".into(),
            replacement: "sila-p4c5-62".into(),
            is_regex: false,
            match_case: false,
            description: None,
        }];

        let engine = TextReplacementEngine::new(&rules);
        let once = engine.apply("p4面板");
        assert_eq!(once, "sila-p4c5-62面板");
        // ASR 后再经 LLM 后处理第二次套用，不应膨胀
        let twice = engine.apply(&once);
        assert_eq!(twice, "sila-p4c5-62面板");
        // 新出现的 p4 仍应替换
        assert_eq!(
            engine.apply("sila-p4c5-62和p4"),
            "sila-p4c5-62和sila-p4c5-62"
        );
    }
}

