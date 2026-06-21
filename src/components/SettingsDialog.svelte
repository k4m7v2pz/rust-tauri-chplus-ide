<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import { settings, themeName } from '../lib/store';
  import type { Settings } from '../lib/types';
  import { invoke } from '@tauri-apps/api/tauri';

  const dispatch = createEventDispatcher<{ close: void }>();

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') dispatch('close');
  }

  let localSettings: Settings;
  settings.subscribe(v => localSettings = JSON.parse(JSON.stringify(v)))();

  let selectedPage = 'appearance';

  // Auto-save on every change
  async function autoSave() {
    settings.set(localSettings);
    themeName.set(localSettings.theme);
    try {
      await invoke('save_settings', { newSettings: localSettings });
    } catch { /* ignore */ }
  }

  function handleThemeChange() {
    themeName.set(localSettings.theme);
    autoSave();
  }
</script>

<svelte:window on:keydown={handleKeydown} />

<div class="dialog-backdrop" on:click={() => dispatch('close')}>
  <div class="dialog-box" style="width: 640px;" on:click|stopPropagation>
    <div class="dialog-title">
      设置
      <button on:click={() => dispatch('close')}>×</button>
    </div>
    <div class="dialog-body" style="display: flex; gap: 16px; min-height: 300px;">
      <!-- Sidebar -->
      <div style="width: 140px; flex-shrink: 0;">
        {#each [
          { id: 'appearance', label: '外观' },
          { id: 'editor', label: '编辑器' },
          { id: 'colors', label: '颜色' },
          { id: 'runtime', label: '运行' },
        ] as page}
          <div
            style="padding: 6px 10px; cursor: pointer; border-radius: 4px; margin-bottom: 2px;
                   {selectedPage === page.id ? 'background: var(--surface-hover); font-weight: 600;' : ''}"
            on:click={() => selectedPage = page.id}
          >{page.label}</div>
        {/each}
      </div>

      <!-- Content -->
      <div style="flex: 1;">
        {#if selectedPage === 'appearance'}
          <div class="settings-group">
            <h3>外观</h3>
            <div class="settings-row">
              <label>主题</label>
              <select class="ide-select" bind:value={localSettings.theme} on:change={handleThemeChange}>
                <option value="浅色">浅色</option>
                <option value="深色">深色</option>
              </select>
            </div>
            <div class="settings-row">
              <label>字体</label>
              <input class="ide-input" bind:value={localSettings.font} on:input={autoSave} style="width:160px;" />
            </div>
            <div class="settings-row">
              <label>字号</label>
              <input class="ide-input" type="number" bind:value={localSettings.font_size} min="10" max="32" on:change={autoSave} />
            </div>
          </div>
        {/if}

        {#if selectedPage === 'editor'}
          <div class="settings-group">
            <h3>编辑器</h3>
            <div class="settings-row">
              <label>制表符宽度</label>
              <input class="ide-input" type="number" bind:value={localSettings.tab_width} min="1" max="8" on:change={autoSave} />
            </div>
            <div class="settings-row">
              <label>使用空格缩进</label>
              <label class="toggle">
                <input type="checkbox" bind:checked={localSettings.indent_use_spaces} on:change={autoSave} />
                <span class="slider"></span>
              </label>
            </div>
            <div class="settings-row">
              <label>高亮匹配括号</label>
              <label class="toggle">
                <input type="checkbox" bind:checked={localSettings.highlight_bracket} on:change={autoSave} />
                <span class="slider"></span>
              </label>
            </div>
            <div class="settings-row">
              <label>高亮当前行</label>
              <label class="toggle">
                <input type="checkbox" bind:checked={localSettings.highlight_current_line} on:change={autoSave} />
                <span class="slider"></span>
              </label>
            </div>
            <div class="settings-row">
              <label>显示行号</label>
              <label class="toggle">
                <input type="checkbox" bind:checked={localSettings.line_numbers} on:change={autoSave} />
                <span class="slider"></span>
              </label>
            </div>
          </div>

          <div class="settings-group" style="margin-top: 16px;">
            <h3>自动保存</h3>
            <div class="settings-row">
              <label>启用自动保存</label>
              <label class="toggle">
                <input type="checkbox" bind:checked={localSettings.auto_save_enabled} on:change={autoSave} />
                <span class="slider"></span>
              </label>
            </div>
            <div class="settings-row">
              <label>间隔（毫秒）</label>
              <input class="ide-input" type="number" bind:value={localSettings.auto_save_interval_ms} step="1000" on:change={autoSave} />
            </div>
          </div>
        {/if}

        {#if selectedPage === 'colors'}
          <div class="settings-group">
            <h3>语法颜色</h3>
            {#each [
              { label: '关键字', key: 'color_keyword' },
              { label: '注释', key: 'color_comment' },
              { label: '字符串', key: 'color_string' },
              { label: '数字', key: 'color_number' },
              { label: '运算符', key: 'color_operator' },
            ] as item}
              <div class="settings-row">
                <label>{item.label}</label>
                <input type="color" bind:value={localSettings[item.key]} on:change={autoSave} style="width: 40px; height: 24px; padding: 0; border: 1px solid var(--border); border-radius: 3px; cursor: pointer;" />
              </div>
            {/each}
          </div>
        {/if}

        {#if selectedPage === 'runtime'}
          <div class="settings-group">
            <h3>运行</h3>
            <div class="settings-row">
              <label>运行时清除输出</label>
              <label class="toggle">
                <input type="checkbox" bind:checked={localSettings.clear_output_on_run} on:change={autoSave} />
                <span class="slider"></span>
              </label>
            </div>
          </div>
        {/if}
      </div>
    </div>
  </div>
</div>
