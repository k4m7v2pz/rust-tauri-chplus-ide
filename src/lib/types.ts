export interface DirEntry {
  name: string;
  path: string;
  is_dir: boolean;
  size: number;
}

export interface FileInfo {
  path: string;
  name: string;
  size: number;
  modified: string;
  created: string;
  is_dir: boolean;
}

export interface RunResult {
  stdout: string;
  stderr: string;
  exit_code: number;
}

export interface SearchMatch {
  line: number;
  column: number;
  length: number;
  line_content: string;
}

export interface KeywordInfo {
  keyword: string;
  doc: string;
  category: string;
}

export interface Settings {
  theme: string;
  font: string;
  font_size: number;
  tab_width: number;
  indent_use_spaces: boolean;
  highlight_bracket: boolean;
  highlight_current_line: boolean;
  line_numbers: boolean;
  word_wrap: boolean;
  scroll_speed: number;
  auto_save_enabled: boolean;
  auto_save_interval_ms: number;
  recent_files_max: number;
  recent_files: string[];
  color_keyword: string;
  color_comment: string;
  color_string: string;
  color_number: string;
  color_operator: string;
  color_background: string;
  color_line_number: string;
  color_current_line: string;
  color_selection: string;
  color_cursor: string;
  chinese_convert_enabled: boolean;
  chinese_exclude_strings: boolean;
  clear_output_on_run: boolean;
}

export interface ThemeColors {
  background: string;
  surface: string;
  surface_hover: string;
  border: string;
  text: string;
  text_secondary: string;
  primary: string;
  primary_hover: string;
  success: string;
  error: string;
  line_number: string;
  current_line: string;
  selection: string;
  cursor: string;
}

export interface TabFile {
  path: string | null;
  name: string;
  content: string;
  saved_content: string;
  is_dirty: boolean;
}
