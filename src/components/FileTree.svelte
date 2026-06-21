<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import { fileTree, projectRoot } from '../lib/store';
  import type { DirEntry } from '../lib/types';

  const dispatch = createEventDispatcher<{ select: string }>();

  let expandedDirs = new Set<string>();

  function toggleDir(path: string) {
    if (expandedDirs.has(path)) {
      expandedDirs.delete(path);
    } else {
      expandedDirs.add(path);
    }
    expandedDirs = expandedDirs; // trigger reactivity
  }

  function handleClick(entry: DirEntry) {
    if (entry.is_dir) {
      toggleDir(entry.path);
    } else {
      dispatch('select', entry.path);
    }
  }
</script>

<div class="file-tree">
  {#each $fileTree as entry (entry.path)}
    <div
      class="file-tree-item"
      on:click={() => handleClick(entry)}
      title={entry.path}
    >
      <span class="ft-icon">
        {#if entry.is_dir}
          {expandedDirs.has(entry.path) ? '📂' : '📁'}
        {:else}
          📄
        {/if}
      </span>
      <span>{entry.name}</span>
    </div>
  {:else}
    <div style="padding: 16px; text-align: center; color: var(--text-secondary); user-select: none;">
      <div style="font-size: 32px; opacity: 0.3; margin-bottom: 8px;">📁</div>
      <div>打开一个目录以浏览文件</div>
    </div>
  {/each}
</div>
