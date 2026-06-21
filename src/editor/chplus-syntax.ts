/**
 * CH+ syntax highlighting support for CodeMirror 6.
 *
 * Defines the language mode with keywords, types, comments, strings, numbers, etc.
 */
import {
  StreamLanguage,
  type StreamParser,
} from '@codemirror/language';

// ── CH+ keyword sets ──

const controlKeywords = new Set([
  '如果', '否则', '否则如果', '当', '对于', '返回', '导入',
  '切换', '选择', '默认', '退出循环', '下一层循环', '主函数',
  '定义', '结构体',
]);

const typeKeywords = new Set([
  '整型', '字符串', '小数', '布尔型', '字符型', '空类型', 'JSON', '数组',
]);

const literalKeywords = new Set([
  '真', '假', '空',
]);

const ioKeywords = new Set([
  '控制台输出', '控制台输入', '控制台换行', '输出', '输入', '系统命令行',
]);

const operatorKeywords = new Set([
  '或', '或者',
]);

const mathFunctions = new Set([
  '幂', '最大值', '最小值', '绝对值', '平方根', '正弦', '余弦', '正切',
]);

const sysFunctions = new Set([
  '获取当前工作目录', '切换工作目录', '获取环境变量值', '设置环境变量', '删除环境变量',
  '列出目录内容', '创建目录', '递归创建目录', '删除文件', '删除目录', '递归删除目录',
  '重命名文件', '获取文件状态', '路径是否存在', '是否为文件', '是否为目录',
  '执行系统命令', '执行命令并获取输出', '连接路径', '获取绝对路径', '获取文件名',
  '获取目录名', '分割路径', '分割文件名和扩展名',
  '获取操作系统名称', '获取操作系统版本', '获取系统架构', '获取系统语言',
  '是Windows系统', '是Linux系统', '是macOS系统', '读取剪贴板文本',
  '写入剪贴板文本', '清空剪贴板', '剪贴板中有文本', '获取用户环境变量',
  '获取用户主目录', '获取临时目录', '获取系统信息摘要', '显示系统信息',
]);

const netFunctions = new Set([
  'HTTP发送请求', 'HTTP获取请求', '解析主机名', '创建套接字', '连接服务器',
  '发送数据', '接收数据', '关闭套接字', 'URL编码', 'URL解码',
  '解析HTTP响应',
]);

const registryFunctions = new Set([
  '读取注册表值', '写入注册表值', '写入注册表字符串值', '写入注册表双字值', '写入注册表四字值',
  '读取注册表值类型', '读取注册表子键列表', '读取注册表值列表',
  '删除注册表值', '删除注册表键',
  '注册表键是否存在', '注册表值是否存在',
  '枚举注册表键', '枚举注册表值',
  '获取注册表键信息', '导出注册表键', '导入注册表文件',
  '监视注册表变化', '设置注册表键权限',
]);

const memFunctions = new Set([
  '分配内存', '释放内存', '复制内存', '设置内存', '比较内存', '移动内存',
]);

// All keywords for quick check
const allKeywordFunctions = new Set([
  ...controlKeywords, ...typeKeywords, ...literalKeywords, ...ioKeywords,
  ...operatorKeywords, ...mathFunctions, ...sysFunctions, ...netFunctions,
  ...registryFunctions, ...memFunctions,
]);

// ── Stream parser ──

const chplusParser: StreamParser<unknown> = {
  token(stream) {
    // Comments: // ...
    if (stream.match(/\/\/.*/)) {
      return 'comment';
    }

    // Block comments: /* ... */
    if (stream.match(/\/\*/)) {
      stream.skipToEnd();
      return 'comment';
    }

    // Strings: "..." or '...'
    if (stream.match(/"/)) {
      while (!stream.eol()) {
        const next = stream.next();
        if (next === '\\') { stream.next(); continue; }
        if (next === '"') break;
      }
      return 'string';
    }
    if (stream.match(/'/)) {
      while (!stream.eol()) {
        const next = stream.next();
        if (next === '\\') { stream.next(); continue; }
        if (next === "'") break;
      }
      return 'string';
    }

    // Numbers: integers and decimals
    if (stream.match(/\d+\.\d+/)) return 'number';
    if (stream.match(/\d+/)) return 'number';

    // Operators
    if (stream.match(/[+\-*/%=!<>]=|&&|\|\||[+\-*/%=!<>&|^~]/)) {
      return 'operator';
    }

    // Chinese keywords - words
    // Try multi-character keywords first (longest match)
    const chineseWord = stream.match(
      /(?:控制台输出|控制台输入|控制台换行|系统命令行|退出循环|下一层循环|否则如果|读取注册表值|写入注册表值|注册表键是否存在|注册表值是否存在|枚举注册表键|枚举注册表值|写入注册表字符串值|写入注册表双字值|写入注册表四字值|读取注册表值类型|读取注册表子键列表|读取注册表值列表|获取注册表键信息|导出注册表键|导入注册表文件|监视注册表变化|设置注册表键权限|删除注册表值|删除注册表键|HTTP发送请求|HTTP获取请求|解析HTTP响应|解析主机名|创建套接字|连接服务器|发送数据|接收数据|关闭套接字|URL编码|URL解码|获取当前工作目录|切换工作目录|获取环境变量值|设置环境变量|删除环境变量|列出目录内容|创建目录|递归创建目录|删除文件|删除目录|递归删除目录|重命名文件|获取文件状态|路径是否存在|是否为文件|是否为目录|执行系统命令|执行命令并获取输出|连接路径|获取绝对路径|获取文件名|获取目录名|分割路径|分割文件名和扩展名|获取操作系统名称|获取操作系统版本|获取系统架构|获取系统语言|是Windows系统|是Linux系统|是macOS系统|读取剪贴板文本|写入剪贴板文本|清空剪贴板|剪贴板中有文本|获取用户环境变量|获取用户主目录|获取临时目录|获取系统信息摘要|显示系统信息|分配内存|释放内存|复制内存|设置内存|比较内存|移动内存|最大值|最小值|绝对值|平方根|正弦|余弦|正切|否则|如果|当|对于|返回|导入|切换|选择|默认|定义|结构体|主函数|整型|字符串|小数|布尔型|字符型|空类型|控制台输出|控制台输入|控制台换行|输出|输入|系统命令行|退出循环|下一层循环|或|或者|真|假|空|数组|幂)/,
    );

    if (chineseWord) {
      const word = chineseWord[0];
      if (controlKeywords.has(word) || typeKeywords.has(word)) return 'keyword';
      if (literalKeywords.has(word)) return 'atom';
      if (ioKeywords.has(word)) return 'keyword';
      if (operatorKeywords.has(word)) return 'operator';
      if (allKeywordFunctions.has(word)) return 'function';
      return 'keyword';
    }

    // Identifiers (English)
    if (stream.match(/[a-zA-Z_]\w*/)) {
      return 'variable';
    }

    // Skip spaces
    stream.next();
    return null;
  },

  startState() {
    return {};
  },
};

export const chplusLanguage = StreamLanguage.define(chplusParser);
