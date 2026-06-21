<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/tauri';
  import { listen } from '@tauri-apps/api/event';
  import { open } from '@tauri-apps/api/dialog';
  import { homeDir } from '@tauri-apps/api/path';
  import {
    themeName, themeColors, isDark, settings,
    openTabs, activeTabIndex, activeTab,
    projectRoot, fileTree,
    outputText, keywords,
    showFindReplace, showHelp, showSettings,
  } from './lib/store';
  import type { TabFile, DirEntry, Settings, RunResult, KeywordInfo } from './lib/types';
  import MenuBar from './components/MenuBar.svelte';
  import FileTree from './components/FileTree.svelte';
  import Editor from './components/Editor.svelte';
  import OutputPanel from './components/OutputPanel.svelte';
  import StatusBar from './components/StatusBar.svelte';
  import FindReplace from './components/FindReplace.svelte';
  import SettingsDialog from './components/SettingsDialog.svelte';
  import HelpDialog from './components/HelpDialog.svelte';

  let editorRef: Editor;
  let sidebarWidth = 260;
  let outputHeight = 200;
  let isResizingSidebar = false;
  let isResizingOutput = false;
  let editorKey = 0; // force re-create on theme change

  // ── Init ──
  onMount(async () => {
    // Load settings
    try {
      const s = await invoke<Settings>('get_settings');
      settings.set(s);
      themeName.set(s.theme);
      updateTheme(s.theme);
    } catch { /* use defaults */ }

    // Load CH+ keywords for help
    try {
      const kws = await invoke<KeywordInfo[]>('get_ch_keywords');
      keywords.set(kws);
    } catch { /* ignore */ }

    // Set project root to home
    try {
      const home = await homeDir();
      projectRoot.set(home);
      await refreshFileTree(home);
    } catch { /* ignore */ }

    // Listen for native macOS menu events
    try {
      const unlisten = await listen<string>('menu-event', (event) => {
        handleMenuAction(event.payload);
      });
      unlisteners.push(unlisten);
    } catch { /* ignore */ }
  });

  function updateTheme(name: string) {
    const isDarkMode = name === '深色' || name === 'dark';
    themeName.set(name);
    loadThemeColors(name);
    editorKey += 1;
  }

  async function loadThemeColors(name: string) {
    try {
      const c = await invoke('get_theme_colors', { themeName: name });
      themeColors.set(c as any);
    } catch { /* ignore */ }
  }

  // ── File operations ──
  async function refreshFileTree(dir?: string) {
    const root = dir || await projectRoot.toPromise();
    if (!root) return;
    try {
      const entries = await invoke<DirEntry[]>('list_directory', { path: root });
      fileTree.set(entries);
    } catch { /* ignore */ }
  }

  async function openFileByPath(path: string) {
    try {
      const content = await invoke<string>('read_file', { path });
      const name = path.split(/[/\\]/).pop() || 'untitled';
      let tabs: TabFile[] = [];
      openTabs.subscribe(v => tabs = v)();
      const existing = tabs.findIndex(t => t.path === path);
      if (existing >= 0) {
        activeTabIndex.set(existing);
        return;
      }
      const tab: TabFile = { path, name, content, saved_content: content, is_dirty: false };
      openTabs.update(t => [...t, tab]);
      activeTabIndex.set(tabs.length);
    } catch (e: any) {
      outputText.update(o => o + `\n[错误] 打开文件失败: ${e}`);
    }
  }

  async function saveCurrentFile() {
    let tab: TabFile | null = null;
    activeTab.subscribe(v => tab = v)();
    if (!tab) return;
    if (!tab.path) { await saveAsCurrentFile(); return; }
    try {
      await invoke('write_file', { path: tab.path, content: tab.content });
      openTabs.update(tabs => tabs.map(t =>
        t.path === tab!.path ? { ...t, saved_content: t.content, is_dirty: false } : t
      ));
      outputText.update(o => o + `\n✓ 已保存: ${tab.path}`);
    } catch (e: any) {
      outputText.update(o => o + `\n[错误] 保存失败: ${e}`);
    }
  }

  async function saveAsCurrentFile() {
    try {
      const result = await open({ multiple: false, filters: [{ name: 'CH+', extensions: ['ch'] }] });
      if (!result) return;
      const path = result as string;
      let tab: TabFile | null = null;
      activeTab.subscribe(v => tab = v)();
      if (!tab) return;
      await invoke('write_file', { path, content: tab.content });
      const name = path.split(/[/\\]/).pop() || 'untitled';
      openTabs.update(tabs => tabs.map(t =>
        t.path === tab!.path ? { ...t, path, name, saved_content: t.content, is_dirty: false } : t
      ));
      outputText.update(o => o + `\n✓ 已另存为: ${path}`);
    } catch { /* ignore */ }
  }

  async function newFile() {
    const tab: TabFile = { path: null, name: '无标题.ch', content: '', saved_content: '', is_dirty: false };
    openTabs.update(t => [...t, tab]);
    let len = 0;
    openTabs.subscribe(v => len = v.length)();
    activeTabIndex.set(len - 1);
  }

  function closeTab(idx: number) {
    openTabs.update(tabs => tabs.filter((_, i) => i !== idx));
    let len = 0;
    openTabs.subscribe(v => len = v.length)();
    if (activeTabIndex.value >= len) activeTabIndex.set(len - 1);
  }

  async function openFolderDialog() {
    try {
      const result = await open({ directory: true, multiple: false });
      if (result) { projectRoot.set(result as string); refreshFileTree(result as string); }
    } catch { /* ignore */ }
  }

  // ── Run ──
  async function runFile() {
    let tab: TabFile | null = null;
    activeTab.subscribe(v => tab = v)();
    if (!tab || !tab.path) {
      outputText.update(o => o + '\n[错误] 请先保存文件再运行');
      return;
    }
    await saveCurrentFile();
    outputText.update(o => o + `\n▶ 运行: ${tab.path}`);
    try {
      const result = await invoke<RunResult>('run_ch_file', { path: tab.path });
      if (result.stdout) outputText.update(o => o + `\n${result.stdout}`);
      if (result.stderr) outputText.update(o => o + `\n[错误] ${result.stderr}`);
      outputText.update(o => o + `\n进程退出码: ${result.exit_code}`);
    } catch (e: any) {
      outputText.update(o => o + `\n[错误] ${e}`);
    }
  }

  // ── Toggle find/replace ──
  function toggleFind() { showFindReplace.update(v => !v); }

  // ── Expose to MenuBar ──
  function handleMenuAction(action: string) {
    switch (action) {
      case 'new': newFile(); break;
      case 'open': openFileDialog(); break;
      case 'save': saveCurrentFile(); break;
      case 'saveAs': saveAsCurrentFile(); break;
      case 'run': runFile(); break;
      case 'find': toggleFind(); break;
      case 'settings': showSettings.set(true); break;
      case 'help': showHelp.set(true); break;
      case 'about': showHelp.set(true); break; // redirect to help for now
      case 'closeWindow': closeWindow(); break;
      case 'exit': closeWindow(); break;
    }
  }

  async function closeWindow() {
    try {
      const { appWindow } = await import('@tauri-apps/api/window');
      await appWindow.close();
    } catch { /* not in Tauri environment */ }
  }

  async function openFileDialog() {
    try {
      const result = await open({ multiple: false, filters: [{ name: 'CH+', extensions: ['ch'] }] });
      if (result) await openFileByPath(result as string);
    } catch { /* ignore */ }
  }

  // ── Resize handlers ──
  function startResizeSidebar(e: MouseEvent) {
    isResizingSidebar = true;
    const startX = e.clientX;
    const startW = sidebarWidth;
    function onMouseMove(ev: MouseEvent) {
      sidebarWidth = Math.max(120, Math.min(500, startW + ev.clientX - startX));
    }
    function onMouseUp() {
      isResizingSidebar = false;
      document.removeEventListener('mousemove', onMouseMove);
      document.removeEventListener('mouseup', onMouseUp);
    }
    document.addEventListener('mousemove', onMouseMove);
    document.addEventListener('mouseup', onMouseUp);
  }

  function startResizeOutput(e: MouseEvent) {
    isResizingOutput = true;
    const startY = e.clientY;
    const startH = outputHeight;
    function onMouseMove(ev: MouseEvent) {
      const mainEl = document.querySelector('.ide-main');
      if (!mainEl) return;
      const rect = mainEl.getBoundingClientRect();
      outputHeight = Math.max(60, Math.min(rect.height - 60, startH + (startY - ev.clientY)));
    }
    function onMouseUp() {
      isResizingOutput = false;
      document.removeEventListener('mousemove', onMouseMove);
      document.removeEventListener('mouseup', onMouseUp);
    }
    document.addEventListener('mousemove', onMouseMove);
    document.addEventListener('mouseup', onMouseUp);
  }

  let unlisteners: (() => void)[] = [];
  onDestroy(() => { unlisteners.forEach(fn => fn()); });
</script>

<div class="ide-layout" class:ide-dark={$isDark}>
  <!-- Menu -->
  <MenuBar on:action={(e) => handleMenuAction(e.detail)} />

  <!-- Body -->
  <div class="ide-body">
    <!-- Sidebar -->
    <div class="ide-sidebar" style="width: {sidebarWidth}px">
      <div class="ide-panel-header">
        项目文件
        <button
          on:click={openFolderDialog}
        >📁 打开目录</button>
      </div>
      <FileTree on:select={(e) => openFileByPath(e.detail)} />
    </div>
    <div
      class="resize-handle-v"
      on:mousedown={startResizeSidebar}
      style="cursor: col-resize;"
    ></div>

    <!-- Main area -->
    <div class="ide-main">
      <!-- Tab bar -->
      <div class="tab-bar">
        {#each $openTabs as tab, i}
          <div
            class="tab-item"
            class:active={i === $activeTabIndex}
            on:click={() => activeTabIndex.set(i)}
            on:mousedown|preventDefault={(e) => {
              if (e.button === 1) closeTab(i); // middle-click close
            }}
          >
            <span class:tab-dirty={tab.is_dirty}>{tab.name}</span>
            <span class="tab-close" on:click|stopPropagation={() => closeTab(i)}>×</span>
          </div>
        {:else}
          <div style="padding: 0 12px; color: var(--text-secondary); font-size: 12px;">欢迎使用 CH+ 中文编辑器</div>
        {/each}
      </div>

      <!-- Find/Replace -->
      {#if $showFindReplace}
        <FindReplace on:close={() => showFindReplace.set(false)} />
      {/if}

      <!-- Editor -->
      <div class="ide-editor-area" style="user-select: text;">
        {#key editorKey}
          <Editor bind:this={editorRef} />
        {/key}
      </div>

      <!-- Output resize handle -->
      <div class="resize-handle-h" on:mousedown={startResizeOutput}></div>

      <!-- Output -->
      <OutputPanel style="height: {outputHeight}px" />
    </div>
  </div>

  <!-- Status bar -->
  <StatusBar on:run={runFile} on:save={saveCurrentFile} />
</div>

<!-- Dialogs -->
{#if $showSettings}
  <SettingsDialog on:close={() => showSettings.set(false)} />
{/if}

{#if $showHelp}
  <HelpDialog on:close={() => showHelp.set(false)} />
{/if}
