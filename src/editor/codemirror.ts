import { EditorView, keymap, lineNumbers, highlightActiveLine, highlightActiveLineGutter } from '@codemirror/view';
import { EditorState, Compartment } from '@codemirror/state';
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
import { bracketMatching, foldGutter, indentOnInput, syntaxHighlighting, defaultHighlightStyle } from '@codemirror/language';
import { closeBrackets } from '@codemirror/autocomplete';
import { searchKeymap, highlightSelectionMatches } from '@codemirror/search';
import { chplusLanguage } from './chplus-syntax';

// Theme compartments for dynamic theming
export const themeComp = new Compartment();
export const fontSizeComp = new Compartment();
export const fontComp = new Compartment();
export const lineNumbersComp = new Compartment();
export const wordWrapComp = new Compartment();

// Dark theme extension
function darkTheme() {
  return EditorView.theme({
    '&': { backgroundColor: '#1E1E1E', color: '#D4D4D4' },
    '.cm-content': { caretColor: '#AEAFAD' },
    '.cm-cursor, .cm-dropCursor': { borderLeftColor: '#AEAFAD' },
    '&.cm-focused .cm-selectionBackground, .cm-selectionBackground, .cm-content ::selection': { backgroundColor: '#264F78' },
    '.cm-activeLine': { backgroundColor: '#2A2D2E' },
    '.cm-gutters': { backgroundColor: '#252526', color: '#858585', border: 'none' },
    '.cm-activeLineGutter': { backgroundColor: '#2A2D2E', color: '#D4D4D4' },
    '.cm-foldPlaceholder': { backgroundColor: '#3E3E42', color: '#858585' },
    '.cm-matchingBracket': { backgroundColor: '#3E3E42', outline: '1px solid #858585' },
    '.cm-nonmatchingBracket': { color: '#F14C4C' },
    '&.cm-focused .cm-cursorLayer': { animation: 'steps(1) cm-blink 1.2s infinite' },
    '.cm-scroller': { fontFamily: "'Cascadia Code', 'Fira Code', 'Consolas', monospace" },
  });
}

// Light theme extension
function lightTheme() {
  return EditorView.theme({
    '&': { backgroundColor: '#FFFFFF', color: '#323130' },
    '.cm-content': { caretColor: '#000000' },
    '.cm-cursor, .cm-dropCursor': { borderLeftColor: '#000000' },
    '&.cm-focused .cm-selectionBackground, .cm-selectionBackground, .cm-content ::selection': { backgroundColor: '#ADD8E6' },
    '.cm-activeLine': { backgroundColor: '#F0F8FF' },
    '.cm-gutters': { backgroundColor: '#F3F2F1', color: '#8E8E8E', border: 'none' },
    '.cm-activeLineGutter': { backgroundColor: '#EDEBE9', color: '#323130' },
    '.cm-foldPlaceholder': { backgroundColor: '#E1DFDD', color: '#605E5C' },
    '.cm-matchingBracket': { backgroundColor: '#E1DFDD', outline: '1px solid #0078D4' },
    '.cm-nonmatchingBracket': { color: '#A80000' },
    '&.cm-focused .cm-cursorLayer': { animation: 'steps(1) cm-blink 1.2s infinite' },
    '.cm-scroller': { fontFamily: "'Cascadia Code', 'Fira Code', 'Consolas', monospace" },
  });
}

// CH+ syntax highlighting colors (CodeMirror class → color)
const chplusHighlight = syntaxHighlighting(defaultHighlightStyle);

/**
 * Create a CodeMirror 6 editor configured for CH+.
 */
export function createEditorView(
  container: Element,
  initialDoc: string,
  isDarkMode: boolean,
  fontSize: number,
  font: string,
  showLineNumbers: boolean,
  enableWordWrap: boolean,
): EditorView {
  const extensions = [
    // Core
    lineNumbers(),
    highlightActiveLine(),
    highlightActiveLineGutter(),
    foldGutter(),
    bracketMatching(),
    closeBrackets(),
    indentOnInput(),

    // History (undo/redo)
    history(),
    keymap.of([
      ...defaultKeymap,
      ...historyKeymap,
      ...searchKeymap,
      indentWithTab,
    ]),

    // Selection highlighting
    highlightSelectionMatches(),

    // CH+ Language
    chplusLanguage,

    // Dynamic compartments
    themeComp.of(isDarkMode ? darkTheme() : lightTheme()),
    fontSizeComp.of(EditorView.theme({
      '&': { fontSize: `${fontSize}px` },
      '.cm-scroller': { fontFamily: `'${font}', 'Cascadia Code', 'Fira Code', 'Consolas', monospace` },
    })),
    fontComp.of(EditorView.theme({
      '.cm-scroller': { fontFamily: `'${font}', 'Cascadia Code', 'Fira Code', 'Consolas', monospace` },
    })),
    lineNumbersComp.of(showLineNumbers ? lineNumbers() : []),
    wordWrapComp.of(enableWordWrap ? EditorView.contentAttributes.of({ class: 'cm-word-wrap' }) : []),
  ];

  const state = EditorState.create({
    doc: initialDoc,
    extensions,
  });

  return new EditorView({ state, parent: container });
}

/**
 * Update editor theme dynamically.
 */
export function updateTheme(view: EditorView, isDark: boolean) {
  view.dispatch({ effects: themeComp.reconfigure(isDark ? darkTheme() : lightTheme()) });
}

/**
 * Update editor font size dynamically.
 */
export function updateFontSize(view: EditorView, size: number) {
  view.dispatch({
    effects: fontSizeComp.reconfigure(EditorView.theme({
      '&': { fontSize: `${size}px` },
    })),
  });
}
