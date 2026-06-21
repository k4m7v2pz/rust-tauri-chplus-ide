<script lang="ts">
  import { onMount, onDestroy, afterUpdate } from 'svelte';
  import { activeTab, isDark, themeName, showFindReplace } from '../lib/store';
  import type { TabFile } from '../lib/types';
  import { createEditorView, updateTheme, updateFontSize } from '../editor/codemirror';

  let editorContainer: HTMLDivElement;
  let view: import('@codemirror/view').EditorView | null = null;
  let containerId = `editor-${Math.random().toString(36).slice(2, 8)}`;

  // Subscribe to active tab changes
  const unsubTab = activeTab.subscribe((tab: TabFile | null) => {
    if (view && tab) {
      const currentText = view.state.doc.toString();
      if (currentText !== tab.content) {
        view.dispatch({
          changes: { from: 0, to: currentText.length, insert: tab.content }
        });
      }
    }
  });

  // Track content changes back to store
  function syncContent() {
    if (!view) return;
    const unsub = view.dom.addEventListener
    const content = view.state.doc.toString();
    activeTab.update((tab: TabFile | null) => {
      if (tab && content !== tab.saved_content) {
        return { ...tab, content, is_dirty: content !== tab.saved_content };
      }
      if (tab && content === tab.saved_content) {
        return { ...tab, content, is_dirty: false };
      }
      return tab;
    });
  }

  let observer: MutationObserver | null = null;

  onMount(() => {
    // Wait a tick for the DOM to be ready
    setTimeout(() => {
      const container = document.getElementById(containerId);
      if (!container) return;

      let isDarkMode = false;
      isDark.subscribe(v => isDarkMode = v)();

      view = createEditorView(container, '', isDarkMode, 14, 'Microsoft YaHei UI', true, false);

      // Listen for changes
      view.dom.addEventListener('input', syncContent);
      view.dom.addEventListener('compositionend', syncContent);

      // Update initial content
      let tab: TabFile | null = null;
      activeTab.subscribe(v => tab = v)();
      if (tab && tab.content) {
        view.dispatch({
          changes: { from: 0, to: view.state.doc.length, insert: tab.content }
        });
      }
    }, 50);
  });

  onDestroy(() => {
    if (view) {
      view.destroy();
      view = null;
    }
  });

  // React to theme changes
  let prevDark = false;
  const unsubDark = isDark.subscribe(v => {
    if (view && v !== prevDark) {
      updateTheme(view, v);
      prevDark = v;
    }
  });
</script>

<div id={containerId} bind:this={editorContainer} style="height: 100%; overflow: hidden;">
  {#if !view && !$activeTab}
    <div class="empty-state">
      <div class="empty-icon">📝</div>
      <div class="empty-text">CH+ 中文编辑器</div>
      <div class="empty-hint">新建或打开一个 .ch 文件开始编辑</div>
      <div style="margin-top: 12px;">
        <button class="ide-btn" on:click={() => {
          import('../App.svelte').then(() => {
            document.querySelector('.menu-bar .menu-item')?.dispatchEvent(new MouseEvent('click'));
          });
        }}>新建文件</button>
      </div>
    </div>
  {/if}
</div>
