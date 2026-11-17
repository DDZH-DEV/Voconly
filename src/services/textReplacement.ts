/**
 * 文本替換服務
 * 封裝文本替換相關的 Tauri 命令與輔助工具
 */

import { invoke } from '../utils/tauri';
import { createLogger } from './log';
import type {
  TextReplacementConfig,
  TextReplacementRule,
  TestReplacementResult,
} from '../types';

const log = createLogger('TextReplacement');

/**
 * 獲取文本替換配置
 */
export async function getTextReplacementConfig(): Promise<TextReplacementConfig> {
  log.debug('getTextReplacementConfig: invoking get_replacement_config...');
  try {
    const result = await invoke<TextReplacementConfig>('get_replacement_config');
    log.debug(`getTextReplacementConfig: rulesCount=${result.rules?.length || 0}`);
    return result;
  } catch (err) {
    log.error(`getTextReplacementConfig failed: ${err}`);
    throw err;
  }
}

/**
 * 保存文本替換配置
 */
export async function saveTextReplacementConfig(
  config: TextReplacementConfig
): Promise<void> {
  log.debug(`saveTextReplacementConfig: enabled=${config.enabled}, rulesCount=${config.rules.length}`);
  try {
    await invoke<void>('save_replacement_config', { config });
    log.debug('saveTextReplacementConfig: saved successfully');
  } catch (err) {
    log.error(`saveTextReplacementConfig failed: ${err}`);
    throw err;
  }
}

/**
 * 在測試沙盒中測試替換規則
 */
export async function testReplacementRules(
  text: string,
  rules: TextReplacementRule[]
): Promise<TestReplacementResult> {
  try {
    return await invoke<TestReplacementResult>('test_replacement_rules', {
      text,
      rules,
    });
  } catch (err) {
    log.error(`testReplacementRules failed: ${err}`);
    throw err;
  }
}

/**
 * 校驗正則表達式語法是否合法
 * @returns { valid: boolean, error?: string }
 */
export function validateRegexPattern(pattern: string): { valid: boolean; error?: string } {
  if (!pattern) {
    return { valid: false, error: 'Pattern cannot be empty' };
  }
  try {
    new RegExp(pattern);
    return { valid: true };
  } catch (e) {
    return { valid: false, error: e instanceof Error ? e.message : String(e) };
  }
}

/**
 * 導出規則為 JSON 文本
 */
export function exportRulesToJson(rules: TextReplacementRule[]): string {
  return JSON.stringify(rules, null, 2);
}

/**
 * 從 JSON 文本導入規則
 */
export function importRulesFromJson(jsonStr: string): TextReplacementRule[] {
  try {
    const parsed = JSON.parse(jsonStr);
    if (!Array.isArray(parsed)) {
      throw new Error('Imported data must be an array of rules');
    }

    return parsed.map((item, index) => {
      if (!item.pattern || typeof item.pattern !== 'string') {
        throw new Error(`Rule at index ${index} is missing a valid pattern`);
      }
      return {
        id: item.id || `rule-${Date.now()}-${index}`,
        enabled: item.enabled !== false,
        pattern: item.pattern,
        replacement: item.replacement ?? '',
        isRegex: Boolean(item.isRegex),
        matchCase: Boolean(item.matchCase),
        description: item.description ? String(item.description) : undefined,
      };
    });
  } catch (err) {
    log.error(`Failed to parse imported rules JSON: ${err}`);
    throw err;
  }
}

export default {
  getTextReplacementConfig,
  saveTextReplacementConfig,
  testReplacementRules,
  validateRegexPattern,
  exportRulesToJson,
  importRulesFromJson,
};

