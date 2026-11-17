import { useState, useEffect } from 'react';
import { useTranslation } from 'react-i18next';
import { validateRegexPattern } from '../../services/textReplacement';
import type { TextReplacementRule } from '../../types';

interface ReplacementRuleModalProps {
  isOpen: boolean;
  rule?: TextReplacementRule | null;
  onSave: (rule: TextReplacementRule) => void;
  onClose: () => void;
}

export default function ReplacementRuleModal({
  isOpen,
  rule,
  onSave,
  onClose,
}: ReplacementRuleModalProps) {
  const { t } = useTranslation();

  const [pattern, setPattern] = useState('');
  const [replacement, setReplacement] = useState('');
  const [isRegex, setIsRegex] = useState(false);
  const [matchCase, setMatchCase] = useState(true);
  const [description, setDescription] = useState('');
  const [regexError, setRegexError] = useState<string | null>(null);

  // 彈窗內部簡易測試沙盒
  const [testInput, setTestInput] = useState('');
  const [testOutput, setTestOutput] = useState('');

  // 初始化彈窗表單
  useEffect(() => {
    if (rule) {
      setPattern(rule.pattern);
      setReplacement(rule.replacement);
      setIsRegex(rule.isRegex);
      setMatchCase(rule.matchCase);
      setDescription(rule.description || '');
      setTestInput(rule.pattern);
    } else {
      setPattern('');
      setReplacement('');
      setIsRegex(false);
      setMatchCase(true);
      setDescription('');
      setTestInput('');
    }
    setRegexError(null);
  }, [rule, isOpen]);

  // 正則表達式校驗與測試預覽
  useEffect(() => {
    if (isRegex && pattern) {
      const validation = validateRegexPattern(pattern);
      if (!validation.valid) {
        setRegexError(validation.error || 'Invalid regex');
        setTestOutput(testInput);
        return;
      }
      setRegexError(null);
      try {
        const re = new RegExp(pattern, matchCase ? 'g' : 'gi');
        setTestOutput(testInput.replace(re, replacement));
      } catch {
        setTestOutput(testInput);
      }
    } else if (pattern) {
      setRegexError(null);
      if (matchCase) {
        setTestOutput(testInput.split(pattern).join(replacement));
      } else {
        const re = new RegExp(pattern.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'gi');
        setTestOutput(testInput.replace(re, replacement));
      }
    } else {
      setRegexError(null);
      setTestOutput(testInput);
    }
  }, [pattern, replacement, isRegex, matchCase, testInput]);

  if (!isOpen) return null;

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!pattern.trim()) return;

    if (isRegex) {
      const validation = validateRegexPattern(pattern);
      if (!validation.valid) {
        setRegexError(validation.error || 'Invalid regex');
        return;
      }
    }

    const newRule: TextReplacementRule = {
      id: rule ? rule.id : `rule-${Date.now()}-${Math.random().toString(36).substring(2, 7)}`,
      enabled: rule ? rule.enabled : true,
      pattern: pattern.trim(),
      replacement,
      isRegex,
      matchCase,
      description: description.trim() || undefined,
    };

    onSave(newRule);
    onClose();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/40 backdrop-blur-xs animate-in fade-in duration-200">
      <div className="bg-white rounded-2xl shadow-2xl max-w-lg w-full overflow-hidden border border-gray-100 flex flex-col max-h-[90vh]">
        {/* Header */}
        <div className="px-6 py-4 border-b border-gray-100 flex items-center justify-between">
          <h3 className="text-lg font-bold text-gray-900">
            {rule ? t('replacement.editRule') : t('replacement.addRule')}
          </h3>
          <button
            onClick={onClose}
            className="text-gray-400 hover:text-gray-600 transition-colors p-1 rounded-lg hover:bg-gray-100"
          >
            <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        </div>

        {/* Form Body */}
        <form onSubmit={handleSubmit} className="p-6 overflow-y-auto space-y-4 flex-1">
          {/* Pattern Type Toggle */}
          <div>
            <label className="block text-xs font-semibold text-gray-700 uppercase tracking-wider mb-1.5">
              {t('replacement.matchType')}
            </label>
            <div className="grid grid-cols-2 gap-2 p-1 bg-gray-100 rounded-xl">
              <button
                type="button"
                onClick={() => setIsRegex(false)}
                className={`py-2 text-xs font-semibold rounded-lg transition-all ${
                  !isRegex ? 'bg-white text-gray-900 shadow-xs' : 'text-gray-600 hover:text-gray-900'
                }`}
              >
                {t('replacement.literalMatch')}
              </button>
              <button
                type="button"
                onClick={() => setIsRegex(true)}
                className={`py-2 text-xs font-semibold rounded-lg transition-all ${
                  isRegex ? 'bg-white text-gray-900 shadow-xs' : 'text-gray-600 hover:text-gray-900'
                }`}
              >
                {t('replacement.regexMatch')}
              </button>
            </div>
          </div>

          {/* Pattern */}
          <div>
            <label className="block text-xs font-semibold text-gray-700 uppercase tracking-wider mb-1.5">
              {isRegex ? t('replacement.regexPattern') : t('replacement.originalText')}
              <span className="text-red-500 ml-1">*</span>
            </label>
            <input
              type="text"
              required
              value={pattern}
              onChange={(e) => setPattern(e.target.value)}
              placeholder={isRegex ? '(\\d+)個蘋果' : '小志'}
              className={`w-full px-3.5 py-2 text-sm border rounded-xl font-mono focus:outline-hidden focus:ring-2 transition-colors ${
                regexError
                  ? 'border-red-300 focus:ring-red-400 bg-red-50/50'
                  : 'border-gray-200 focus:ring-gray-900 focus:border-transparent'
              }`}
            />
            {regexError && (
              <p className="mt-1.5 text-xs text-red-600 font-mono">{regexError}</p>
            )}
          </div>

          {/* Replacement */}
          <div>
            <label className="block text-xs font-semibold text-gray-700 uppercase tracking-wider mb-1.5">
              {t('replacement.replacementText')}
            </label>
            <input
              type="text"
              value={replacement}
              onChange={(e) => setReplacement(e.target.value)}
              placeholder={isRegex ? '$1隻蘋果' : '小智'}
              className="w-full px-3.5 py-2 text-sm border border-gray-200 rounded-xl font-mono focus:outline-hidden focus:ring-2 focus:ring-gray-900 focus:border-transparent transition-colors"
            />
            {isRegex && (
              <p className="mt-1 text-xs text-gray-500">
                {t('replacement.regexHint')}
              </p>
            )}
          </div>

          {/* Options */}
          <div className="flex items-center gap-2 pt-1">
            <input
              type="checkbox"
              id="matchCase"
              checked={matchCase}
              onChange={(e) => setMatchCase(e.target.checked)}
              className="w-4 h-4 text-gray-900 border-gray-300 rounded-sm focus:ring-gray-900"
            />
            <label htmlFor="matchCase" className="text-sm text-gray-700 cursor-pointer select-none">
              {t('replacement.matchCase')}
            </label>
          </div>

          {/* Description */}
          <div>
            <label className="block text-xs font-semibold text-gray-700 uppercase tracking-wider mb-1.5">
              {t('replacement.description')}
            </label>
            <input
              type="text"
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              placeholder={t('replacement.descriptionPlaceholder')}
              className="w-full px-3.5 py-2 text-sm border border-gray-200 rounded-xl focus:outline-hidden focus:ring-2 focus:ring-gray-900 focus:border-transparent transition-colors"
            />
          </div>

          {/* Quick Preview Area */}
          <div className="p-3.5 bg-gray-50 border border-gray-100 rounded-xl space-y-2">
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold text-gray-600">{t('replacement.quickTest')}</span>
              {testInput && testOutput !== testInput && (
                <span className="text-xs font-medium text-emerald-600 bg-emerald-50 px-2 py-0.5 rounded-full">
                  {t('replacement.matched')}
                </span>
              )}
            </div>
            <input
              type="text"
              value={testInput}
              onChange={(e) => setTestInput(e.target.value)}
              placeholder={t('replacement.testPlaceholder')}
              className="w-full px-3 py-1.5 text-xs bg-white border border-gray-200 rounded-lg focus:outline-hidden focus:border-gray-400"
            />
            <div className="text-xs text-gray-700 bg-white p-2.5 rounded-lg border border-gray-200 min-h-[32px] break-all font-mono">
              <span className="text-gray-400 select-none mr-1">➔</span>
              {testOutput || <span className="text-gray-400">{t('replacement.noOutput')}</span>}
            </div>
          </div>

          {/* Footer Actions */}
          <div className="pt-2 flex items-center justify-end gap-2.5">
            <button
              type="button"
              onClick={onClose}
              className="px-4 py-2 text-sm font-medium text-gray-700 hover:bg-gray-100 rounded-xl transition-colors cursor-pointer"
            >
              {t('common.cancel')}
            </button>
            <button
              type="submit"
              disabled={!pattern.trim() || Boolean(regexError)}
              className="px-5 py-2 text-sm font-semibold text-white bg-gray-900 hover:bg-black rounded-xl transition-colors disabled:opacity-50 disabled:cursor-not-allowed cursor-pointer shadow-xs"
            >
              {t('common.save')}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}

