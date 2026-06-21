use crate::SearchMatch;
use regex::Regex;

/// Search for a regex `pattern` in a file and return all matches with line info.
pub fn search_in_file(path: &str, pattern: &str) -> Result<Vec<SearchMatch>, String> {
    let content = std::fs::read_to_string(path).map_err(|e| format!("读取文件失败: {}", e))?;

    let re = Regex::new(pattern).map_err(|e| format!("正则表达式无效: {}", e))?;

    let mut results = Vec::new();

    for (line_idx, line) in content.lines().enumerate() {
        for m in re.find_iter(line) {
            results.push(SearchMatch {
                line: line_idx + 1, // 1-indexed
                column: m.start() + 1,
                length: m.end() - m.start(),
                line_content: line.to_string(),
            });
        }
    }

    Ok(results)
}
