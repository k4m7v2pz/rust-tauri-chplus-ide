import { writable, derived } from 'svelte/store';
import type { TabFile, Settings, ThemeColors, KeywordInfo, DirEntry } from './types';

// ── Theme ──
export const themeName = writable<string>('浅色');
export const themeColors = writable<ThemeColors>({
  background: '#FFFFFF', surface: '#F3F2F1', surface_hover: '#EDEBE9',
  border: '#E1DFDD', text: '#323130', text_secondary: '#605E5C',
  primary: '#0078D4', primary_hover: '#106EBE', success: '#107C10',
  error: '#A80000', line_number: '#8E8E8E', current_line: '#F0F8FF',
  selection: '#ADD8E6', cursor: '#000000',
});

export const isDark = derived(themeName, $n => $n === '深色' || $n === 'dark');

// ── Settings ──
export const settings = writable<Settings>({
  theme: '浅色', font: 'Microsoft YaHei UI', font_size: 14,
  tab_width: 4, indent_use_spaces: false, highlight_bracket: true,
  highlight_current_line: true, line_numbers: true, word_wrap: false,
  scroll_speed: 3, auto_save_enabled: false, auto_save_interval_ms: 300000,
  recent_files_max: 10, recent_files: [],
  color_keyword: '#0000FF', color_comment: '#808080', color_string: '#FF0000',
  color_number: '#FF8C00', color_operator: '#000000', color_background: '#FFFFFF',
  color_line_number: '#808080', color_current_line: '#F0F8FF',
  color_selection: '#ADD8E6', color_cursor: '#000000',
  chinese_convert_enabled: false, chinese_exclude_strings: true,
  clear_output_on_run: false,
});

// ── Open tabs ──
export const openTabs = writable<TabFile[]>([]);
export const activeTabIndex = writable<number>(-1);
export const activeTab = derived([openTabs, activeTabIndex], ([$tabs, $idx]) =>
  $idx >= 0 && $idx < $tabs.length ? $tabs[$idx] : null
);

// ── Project / file tree ──
export const projectRoot = writable<string>('');
export const fileTree = writable<DirEntry[]>([]);

// ── Output ──
export const outputText = writable<string>('');

// ── Find/Replace ──
export const showFindReplace = writable<boolean>(false);
export const findPattern = writable<string>('');

// ── Help ──
export const keywords = writable<KeywordInfo[]>([]);
export const showHelp = writable<boolean>(false);
export const helpKeyword = writable<string>('');

// ── Settings dialog ──
export const showSettings = writable<boolean>(false);
