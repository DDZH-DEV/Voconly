import { useState, useEffect, useMemo, useRef } from 'react';
import { useTranslation } from 'react-i18next';
import {
  getTextReplacementConfig,
  saveTextReplacementConfig,
  testReplacementRules,
  exportRulesToJson,
  importRulesFromJson,
} from '../../services/textReplacement';
import { createLogger } from '../../services/log';
import { useToast } from '../ui/Toast';
import ReplacementRuleModal from './ReplacementRuleModal';
import type { TextReplacementConfig, TextReplacementRule, TestReplacementResult } from '../../types';

const log = createLogger('SettingsReplacement');

export default function SettingsReplacement() {
  const { t } = useTranslation();
  const { showToast } = useToast();

  const [config, setConfig] = useState<TextReplacementConfig>({
    enabled: true,
    rules: [],
  });
  const [loading, setLoading] = useState(true);
  const [searchQuery, setSearchQuery] = useState('');

  // 模態框狀態
  const [isModalOpen, setIsModalOpen] = useState(false);
  const [editingRule, setEditingRule] = useState<TextReplacementRule | null>(null);

  // 導入 JSON 彈窗
  const [isImportModalOpen, setIsImportModalOpen] = useState(false);
  const [importJsonText, setImportJsonText] = useState('');
  const [importError, setImportError] = useState<string | null>(null);

  // 測試沙盒狀態
  const [sandboxInput, setSandboxInput] = useState('今天小志來了，吃了2個蘋果。');
  const [sandboxResult, setSandboxResult] = useState<TestReplacementResult | null>(null);
  const [isTesting, setIsTesting] = useState(false);

  // 防抖定時器
  const saveTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  // 待落盘配置（卸载时冲刷，避免防抖窗口内切走丢数据）
  const pendingConfigRef = useRef<TextReplacementConfig | null>(null);

  // 加載配置
  useEffect(() => {
    async function loadConfig() {
      try {
        setLoading(true);
        const data = await getTextReplacementConfig();
        setConfig(data);
      } catch (err) {
        log.error(`Failed to load replacement config: ${err}`);
        showToast({
          type: 'error',
          title: t('replacement.loadError'),
        });
      } finally {
        setLoading(false);
      }
    }
    loadConfig();
  }, [showToast, t]);

  // 立即持久化（导入等关键操作不走防抖，避免关应用丢规则）
  const persistConfig = async (newConfig: TextReplacementConfig, toastMsg?: string) => {
    try {
      await saveTextReplacementConfig(newConfig);
      if (pendingConfigRef.current === newConfig) {
        pendingConfigRef.current = null;
      }
      if (toastMsg) {
        showToast({
          type: 'success',
          title: toastMsg,
        });
      }
    } catch (err) {
      log.error(`Failed to save config: ${err}`);
      showToast({
        type: 'error',
        title: t('replacement.saveError'),
      });
    }
  };

  // 保存配置（帶防抖與即時更新；開關/排序等用防抖）
  const updateAndSaveConfig = (newConfig: TextReplacementConfig, toastMsg?: string, immediate = false) => {
    setConfig(newConfig);
    pendingConfigRef.current = newConfig;

    if (saveTimeoutRef.current) {
      clearTimeout(saveTimeoutRef.current);
      saveTimeoutRef.current = null;
    }

    if (immediate) {
      void persistConfig(newConfig, toastMsg);
      return;
    }

    saveTimeoutRef.current = setTimeout(() => {
      void persistConfig(newConfig, toastMsg);
    }, 400);
  };

  // 卸载时冲刷未写出的防抖保存
  useEffect(() => {
    return () => {
      if (saveTimeoutRef.current) {
        clearTimeout(saveTimeoutRef.current);
        saveTimeoutRef.current = null;
      }
      const pending = pendingConfigRef.current;
      if (pending) {
        pendingConfigRef.current = null;
        void saveTextReplacementConfig(pending).catch((err) => {
          log.error(`Failed to flush replacement config on unmount: ${err}`);
        });
      }
    };
  }, []);

  // 全局開關切換
  const handleToggleGlobal = () => {
    const updated = { ...config, enabled: !config.enabled };
    updateAndSaveConfig(
      updated,
      updated.enabled ? t('replacement.enabledToast') : t('replacement.disabledToast')
    );
  };

  // 單條規則開關切換
  const handleToggleRule = (id: string) => {
    const updatedRules = config.rules.map((rule) =>
      rule.id === id ? { ...rule, enabled: !rule.enabled } : rule
    );
    updateAndSaveConfig({ ...config, rules: updatedRules });
  };

  // 刪除規則
  const handleDeleteRule = (id: string) => {
    const updatedRules = config.rules.filter((rule) => rule.id !== id);
    updateAndSaveConfig(
      { ...config, rules: updatedRules },
      t('replacement.ruleDeleted')
    );
  };

  // 上移規則
  const handleMoveUp = (index: number) => {
    if (index === 0) return;
    const updatedRules = [...config.rules];
    const temp = updatedRules[index];
    updatedRules[index] = updatedRules[index - 1];
    updatedRules[index - 1] = temp;
    updateAndSaveConfig({ ...config, rules: updatedRules });
  };

  // 下移規則
  const handleMoveDown = (index: number) => {
    if (index === config.rules.length - 1) return;
    const updatedRules = [...config.rules];
    const temp = updatedRules[index];
    updatedRules[index] = updatedRules[index + 1];
    updatedRules[index + 1] = temp;
    updateAndSaveConfig({ ...config, rules: updatedRules });
  };

  // 保存單條規則（新增或修改）
  const handleSaveRule = (savedRule: TextReplacementRule) => {
    const exists = config.rules.some((r) => r.id === savedRule.id);
    let updatedRules: TextReplacementRule[];
    if (exists) {
      updatedRules = config.rules.map((r) => (r.id === savedRule.id ? savedRule : r));
    } else {
      updatedRules = [savedRule, ...config.rules];
    }
    updateAndSaveConfig(
      { ...config, rules: updatedRules },
      exists ? t('replacement.ruleUpdated') : t('replacement.ruleAdded')
    );
  };

  // 導出規則
  const handleExport = () => {
    try {
      const jsonStr = exportRulesToJson(config.rules);
      const blob = new Blob([jsonStr], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `voconly-replacement-rules-${new Date().toISOString().slice(0, 10)}.json`;
      a.click();
      URL.revokeObjectURL(url);
      showToast({
        type: 'success',
        title: t('replacement.exportSuccess'),
      });
    } catch (err) {
      log.error(`Failed to export rules: ${err}`);
      showToast({
        type: 'error',
        title: t('replacement.exportFailed'),
      });
    }
  };

  // 導入規則提交
  const handleImportSubmit = () => {
    try {
      setImportError(null);
      const imported = importRulesFromJson(importJsonText);
      if (imported.length === 0) {
        setImportError(t('replacement.emptyImport'));
        return;
      }
      // 合併新舊規則，避免 ID 重複
      const existingIds = new Set(config.rules.map((r) => r.id));
      const deduplicated = imported.map((r) => {
        if (existingIds.has(r.id)) {
          return { ...r, id: `rule-${Date.now()}-${Math.random().toString(36).substring(2, 7)}` };
        }
        return r;
      });

      const updatedRules = [...deduplicated, ...config.rules];
      updateAndSaveConfig(
        { ...config, rules: updatedRules },
        t('replacement.importSuccess', { count: deduplicated.length }),
        true // 导入立即落盘，避免防抖窗口内退出导致丢失
      );
      setIsImportModalOpen(false);
      setImportJsonText('');
    } catch (err) {
      setImportError(err instanceof Error ? err.message : String(err));
    }
  };

  // 執行測試沙盒
  useEffect(() => {
    if (!sandboxInput.trim()) {
      setSandboxResult(null);
      return;
    }

    const timer = setTimeout(async () => {
      try {
        setIsTesting(true);
        // 使用啟用的規則進行測試
        const activeRules = config.rules.filter((r) => r.enabled);
        const res = await testReplacementRules(sandboxInput, activeRules);
        setSandboxResult(res);
      } catch (err) {
        log.error(`Sandbox test failed: ${err}`);
      } finally {
        setIsTesting(false);
      }
    }, 250);

    return () => clearTimeout(timer);
  }, [sandboxInput, config.rules]);

  // 過濾後的規則列表
  const filteredRules = useMemo(() => {
    if (!searchQuery.trim()) return config.rules;
    const query = searchQuery.toLowerCase();
    return config.rules.filter(
      (r) =>
        r.pattern.toLowerCase().includes(query) ||
        r.replacement.toLowerCase().includes(query) ||
        (r.description && r.description.toLowerCase().includes(query))
    );
  }, [config.rules, searchQuery]);

  if (loading) {
    return (
      <div className="flex items-center justify-center p-12 text-sm text-gray-500">
        <svg className="animate-spin -ml-1 mr-3 h-5 w-5 text-gray-500" fill="none" viewBox="0 0 24 24">
          <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" />
          <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8v8H4z" />
        </svg>
        {t('common.loading')}
      </div>
    );
  }

  return (
    <div className="space-y-6">
      {/* 頂部標題與總開關 */}
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4 pb-4 border-b border-gray-100">
        <div>
          <div className="flex items-center gap-2 mb-1">
            <h2 className="text-xl font-bold text-gray-900">{t('replacement.title')}</h2>
            {config.enabled && (
              <span className="px-2 py-0.5 text-xs font-semibold text-emerald-700 bg-emerald-50 rounded-full border border-emerald-200">
                {t('common.enabled')}
              </span>
            )}
          </div>
          <p className="text-xs text-gray-500">{t('replacement.subtitle')}</p>
        </div>

        <div className="flex items-center gap-3">
          <button
            onClick={handleToggleGlobal}
            className={`relative inline-flex h-6 w-11 items-center rounded-full transition-colors cursor-pointer focus:outline-hidden ${
              config.enabled ? 'bg-gray-900' : 'bg-gray-200'
            }`}
          >
            <span
              className={`inline-block h-4 w-4 transform rounded-full bg-white transition-transform ${
                config.enabled ? 'translate-x-6' : 'translate-x-1'
              }`}
            />
          </button>
        </div>
      </div>

      {/* 搜索與操作欄 */}
      <div className="flex flex-col sm:flex-row items-center justify-between gap-3">
        {/* 搜索框 */}
        <div className="relative w-full sm:w-72">
          <svg
            className="w-4 h-4 absolute left-3 top-2.5 text-gray-400"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
          </svg>
          <input
            type="text"
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            placeholder={t('replacement.searchPlaceholder')}
            className="w-full pl-9 pr-3.5 py-1.5 text-xs border border-gray-200 rounded-xl focus:outline-hidden focus:ring-2 focus:ring-gray-900 focus:border-transparent transition-colors bg-white"
          />
        </div>

        {/* 按鈕組 */}
        <div className="flex items-center gap-2 w-full sm:w-auto justify-end">
          <button
            onClick={() => setIsImportModalOpen(true)}
            className="px-3 py-1.5 text-xs font-medium text-gray-700 bg-white border border-gray-200 hover:bg-gray-50 rounded-xl transition-colors cursor-pointer flex items-center gap-1.5 shadow-2xs"
          >
            <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" />
            </svg>
            {t('replacement.import')}
          </button>
          <button
            onClick={handleExport}
            disabled={config.rules.length === 0}
            className="px-3 py-1.5 text-xs font-medium text-gray-700 bg-white border border-gray-200 hover:bg-gray-50 rounded-xl transition-colors disabled:opacity-40 cursor-pointer flex items-center gap-1.5 shadow-2xs"
          >
            <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" />
            </svg>
            {t('replacement.export')}
          </button>
          <button
            onClick={() => {
              setEditingRule(null);
              setIsModalOpen(true);
            }}
            className="px-3.5 py-1.5 text-xs font-semibold text-white bg-gray-900 hover:bg-black rounded-xl transition-colors cursor-pointer flex items-center gap-1.5 shadow-xs"
          >
            <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
            </svg>
            {t('replacement.addRule')}
          </button>
        </div>
      </div>

      {/* 規則列表 */}
      <div className="bg-white border border-gray-100 rounded-2xl shadow-xs overflow-hidden">
        {filteredRules.length === 0 ? (
          <div className="py-12 text-center">
            <svg
              className="w-10 h-10 mx-auto text-gray-300 mb-2"
              fill="none"
              stroke="currentColor"
              viewBox="0 0 24 24"
            >
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
            </svg>
            <p className="text-sm font-medium text-gray-600">
              {searchQuery ? t('replacement.noSearchResults') : t('replacement.emptyRules')}
            </p>
            <p className="text-xs text-gray-400 mt-1">{t('replacement.emptyRulesHint')}</p>
          </div>
        ) : (
          <div className="divide-y divide-gray-100">
            {filteredRules.map((rule, index) => (
              <div
                key={rule.id}
                className={`p-3.5 sm:px-4 flex items-center justify-between gap-3 hover:bg-gray-50/70 transition-colors ${
                  !rule.enabled ? 'opacity-60 bg-gray-50/30' : ''
                }`}
              >
                {/* 開關 + 規則圖標 */}
                <div className="flex items-center gap-3 min-w-0 flex-1">
                  <input
                    type="checkbox"
                    checked={rule.enabled}
                    onChange={() => handleToggleRule(rule.id)}
                    className="w-4 h-4 text-gray-900 border-gray-300 rounded-sm focus:ring-gray-900 cursor-pointer"
                  />

                  {/* 規則主要內容 */}
                  <div className="flex flex-col gap-1 min-w-0 flex-1">
                    <div className="flex items-center gap-2 flex-wrap text-sm">
                      <span className="font-mono font-medium text-gray-900 bg-gray-100 px-2 py-0.5 rounded-md border border-gray-200">
                        {rule.pattern}
                      </span>
                      <span className="text-gray-400 select-none text-xs">➔</span>
                      <span className="font-mono font-medium text-emerald-800 bg-emerald-50 px-2 py-0.5 rounded-md border border-emerald-200">
                        {rule.replacement || <span className="text-gray-400 italic font-sans">{t('replacement.emptyDelete')}</span>}
                      </span>

                      {/* 標籤徽章 */}
                      {rule.isRegex && (
                        <span className="px-1.5 py-0.5 text-[10px] font-semibold text-purple-700 bg-purple-50 rounded-md border border-purple-200">
                          Regex
                        </span>
                      )}
                      {rule.matchCase && (
                        <span className="px-1.5 py-0.5 text-[10px] font-semibold text-blue-700 bg-blue-50 rounded-md border border-blue-200">
                          Aa
                        </span>
                      )}
                    </div>

                    {rule.description && (
                      <p className="text-xs text-gray-400 truncate">{rule.description}</p>
                    )}
                  </div>
                </div>

                {/* 操作組 */}
                <div className="flex items-center gap-1 shrink-0">
                  <button
                    onClick={() => handleMoveUp(index)}
                    disabled={index === 0}
                    title={t('replacement.moveUp')}
                    className="p-1.5 text-gray-400 hover:text-gray-600 hover:bg-gray-100 rounded-lg disabled:opacity-20 cursor-pointer"
                  >
                    <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 15l7-7 7 7" />
                    </svg>
                  </button>
                  <button
                    onClick={() => handleMoveDown(index)}
                    disabled={index === filteredRules.length - 1}
                    title={t('replacement.moveDown')}
                    className="p-1.5 text-gray-400 hover:text-gray-600 hover:bg-gray-100 rounded-lg disabled:opacity-20 cursor-pointer"
                  >
                    <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
                    </svg>
                  </button>
                  <button
                    onClick={() => {
                      setEditingRule(rule);
                      setIsModalOpen(true);
                    }}
                    title={t('common.edit')}
                    className="p-1.5 text-gray-400 hover:text-gray-900 hover:bg-gray-100 rounded-lg cursor-pointer"
                  >
                    <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" />
                    </svg>
                  </button>
                  <button
                    onClick={() => handleDeleteRule(rule.id)}
                    title={t('common.delete')}
                    className="p-1.5 text-gray-400 hover:text-red-600 hover:bg-red-50 rounded-lg cursor-pointer"
                  >
                    <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                    </svg>
                  </button>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>

      {/* 底部：在線測試沙盒 */}
      <div className="bg-gray-50 border border-gray-200/80 rounded-2xl p-4 sm:p-5 space-y-3">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <svg className="w-4 h-4 text-gray-700" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19.428 15.428a2 2 0 00-1.022-.547l-2.387-.477a6 6 0 00-3.86.517l-.318.158a6 6 0 01-3.86.517L6.05 15.21a2 2 0 00-1.806.547M8 4h8l-1 1v5.172a2 2 0 00.586 1.414l5 5c1.26 1.26.367 3.414-1.415 3.414H4.828c-1.782 0-2.674-2.154-1.414-3.414l5-5A2 2 0 009 10.172V5L8 4z" />
            </svg>
            <h3 className="text-sm font-bold text-gray-900">{t('replacement.sandboxTitle')}</h3>
          </div>
          {isTesting && (
            <span className="text-xs text-gray-400">{t('replacement.testing')}</span>
          )}
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          {/* 測試輸入 */}
          <div>
            <label className="block text-xs font-semibold text-gray-500 mb-1">
              {t('replacement.testInputLabel')}
            </label>
            <textarea
              rows={3}
              value={sandboxInput}
              onChange={(e) => setSandboxInput(e.target.value)}
              placeholder={t('replacement.sandboxPlaceholder')}
              className="w-full px-3 py-2 text-xs font-mono bg-white border border-gray-200 rounded-xl focus:outline-hidden focus:ring-2 focus:ring-gray-900 focus:border-transparent resize-none"
            />
          </div>

          {/* 測試輸出 */}
          <div>
            <label className="block text-xs font-semibold text-gray-500 mb-1">
              {t('replacement.testOutputLabel')}
            </label>
            <div className="w-full h-[76px] px-3 py-2 text-xs font-mono bg-white border border-gray-200 rounded-xl overflow-y-auto break-all text-gray-800">
              {sandboxResult ? (
                sandboxResult.replacedText
              ) : (
                <span className="text-gray-400">{t('replacement.noOutput')}</span>
              )}
            </div>
          </div>
        </div>

        {/* 命中規則統計 */}
        {sandboxResult && sandboxResult.matchedRules.length > 0 && (
          <div className="pt-2 border-t border-gray-200/60 flex items-center gap-2 flex-wrap">
            <span className="text-xs font-semibold text-gray-600">{t('replacement.matchedRules')}:</span>
            {sandboxResult.matchedRules.map((m) => (
              <span
                key={m.ruleId}
                className="inline-flex items-center gap-1 text-[11px] font-mono font-medium text-emerald-800 bg-emerald-50 border border-emerald-200 px-2 py-0.5 rounded-md"
              >
                <span>{m.pattern}</span>
                <span className="text-emerald-500 select-none">×{m.matchCount}</span>
              </span>
            ))}
          </div>
        )}
      </div>

      {/* 規則編輯彈窗 */}
      <ReplacementRuleModal
        isOpen={isModalOpen}
        rule={editingRule}
        onSave={handleSaveRule}
        onClose={() => {
          setIsModalOpen(false);
          setEditingRule(null);
        }}
      />

      {/* JSON 導入彈窗 */}
      {isImportModalOpen && (
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/40 backdrop-blur-xs animate-in fade-in duration-200">
          <div className="bg-white rounded-2xl shadow-2xl max-w-md w-full overflow-hidden border border-gray-100 flex flex-col">
            <div className="px-6 py-4 border-b border-gray-100 flex items-center justify-between">
              <h3 className="text-base font-bold text-gray-900">{t('replacement.importTitle')}</h3>
              <button
                onClick={() => setIsImportModalOpen(false)}
                className="text-gray-400 hover:text-gray-600 p-1 rounded-lg"
              >
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                </svg>
              </button>
            </div>
            <div className="p-6 space-y-3">
              <p className="text-xs text-gray-500">{t('replacement.importDesc')}</p>
              <textarea
                rows={6}
                value={importJsonText}
                onChange={(e) => setImportJsonText(e.target.value)}
                placeholder='[ { "pattern": "小志", "replacement": "小智" } ]'
                className="w-full px-3 py-2 text-xs font-mono border border-gray-200 rounded-xl focus:outline-hidden focus:ring-2 focus:ring-gray-900"
              />
              {importError && (
                <p className="text-xs text-red-600">{importError}</p>
              )}
              <div className="flex justify-end gap-2 pt-2">
                <button
                  onClick={() => setIsImportModalOpen(false)}
                  className="px-4 py-2 text-xs font-medium text-gray-700 hover:bg-gray-100 rounded-xl"
                >
                  {t('common.cancel')}
                </button>
                <button
                  onClick={handleImportSubmit}
                  disabled={!importJsonText.trim()}
                  className="px-4 py-2 text-xs font-semibold text-white bg-gray-900 hover:bg-black rounded-xl disabled:opacity-50"
                >
                  {t('replacement.confirmImport')}
                </button>
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

