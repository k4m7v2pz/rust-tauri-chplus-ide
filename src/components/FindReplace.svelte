<script lang="ts">
  import { createEventDispatcher } from 'svelte';

  const dispatch = createEventDispatcher<{ close: void }>();

  let findText = '';
  let replaceText = '';
  let matchCount = 0;

  function doFind() {
    if (!findText) return;
    // Use window.find for basic text search
    try {
      const found = window.find(findText);
      if (!found) {
        matchCount = 0;
      }
    } catch { /* ignore */ }
  }

  function doReplace() {
    if (!findText) return;
    // Simple replace using the current selection
    const sel = window.getSelection();
    if (sel && sel.toString() === findText) {
      sel.deleteFromDocument();
      sel.insertNode(document.createTextNode(replaceText));
    }
  }

  function doReplaceAll() {
    if (!findText) return;
    const editor = document.querySelector('.cm-content');
    if (!editor) return;
    const text = editor.textContent || '';
    const replaced = text.replaceAll(findText, replaceText);
    // This is simplified - a real implementation would dispatch CodeMirror changes
  }
</script>

<div class="find-replace">
  <div class="fr-row">
    <input
      class="ide-input"
      placeholder="查找..."
      bind:value={findText}
      on:input={doFind}
      on:keydown={(e) => { if (e.key === 'Enter') doFind(); }}
      style="flex: 1;"
    />
    <span class="fr-count">{matchCount > 0 ? `${matchCount} 个匹配` : ''}</span>
    <button class="ide-btn" on:click={doFind}>查找</button>
    <button class="ide-btn" on:click={() => window.find(findText, false, true)} title="查找上一个">↑</button>
    <button class="ide-btn" on:click={() => window.find(findText)} title="查找下一个">↓</button>
    <button
      style="background: none; border: none; cursor: pointer; color: var(--text-secondary); font-size: 16px;"
      on:click={() => dispatch('close')}
    >×</button>
  </div>
  <div class="fr-row">
    <input
      class="ide-input"
      placeholder="替换为..."
      bind:value={replaceText}
      style="flex: 1;"
    />
    <button class="ide-btn-secondary" on:click={doReplace}>替换</button>
    <button class="ide-btn-secondary" on:click={doReplaceAll}>全部替换</button>
  </div>
</div>
