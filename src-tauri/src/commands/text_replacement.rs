//! 文本替換 Tauri 命令

use crate::config::AppServices;
use crate::text_replacement::{
    TestReplacementResult, TextReplacementConfig, TextReplacementEngine, TextReplacementRule,
};
use tauri::State;

/// 獲取文本替換配置
#[tauri::command]
pub fn get_replacement_config(
    services: State<'_, AppServices>,
) -> Result<TextReplacementConfig, String> {
    let config = services
        .config
        .lock()
        .map_err(|e| format!("Failed to lock config: {}", e))?;
    Ok(config.text_replacement.clone())
}

/// 保存文本替換配置
#[tauri::command]
pub fn save_replacement_config(
    services: State<'_, AppServices>,
    config: TextReplacementConfig,
) -> Result<(), String> {
    log::info!(
        "[TextReplacement] 保存替換配置, 啟用: {}, 規則數: {}",
        config.enabled,
        config.rules.len()
    );

    let mut app_config = services
        .config
        .lock()
        .map_err(|e| format!("Failed to lock config: {}", e))?;
    app_config.text_replacement = config;

    // 持久化到磁盤文件
    let config_path = crate::config::get_config_path()?;
    let content = serde_json::to_string_pretty(&*app_config)
        .map_err(|e| format!("Failed to serialize config: {}", e))?;
    std::fs::write(&config_path, content).map_err(|e| format!("Failed to write config: {}", e))?;

    log::info!("[TextReplacement] 替換配置已成功保存");
    Ok(())
}

/// 測試沙盒專用：使用指定規則在文本上進行模擬替換演練
#[tauri::command]
pub fn test_replacement_rules(
    text: String,
    rules: Vec<TextReplacementRule>,
) -> Result<TestReplacementResult, String> {
    let engine = TextReplacementEngine::new(&rules);
    let result = engine.test_apply(&text);
    Ok(result)
}

