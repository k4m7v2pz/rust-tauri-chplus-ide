<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import { activeTab } from '../lib/store';

  const dispatch = createEventDispatcher<{ run: void; save: void }>();
</script>

<div class="status-bar">
  <div class="status-left">
    <span>CH+ 中文编辑器 v1.0</span>
    {#if $activeTab}
      <span>|</span>
      <span>{$activeTab.name}</span>
      {#if $activeTab.is_dirty}
        <span style="color: #FFD700;">● 未保存</span>
      {/if}
    {/if}
  </div>
  <div class="status-right">
    <span
      style="cursor: pointer; text-decoration: underline; opacity: 0.8;"
      on:click={() => dispatch('save')}
    >💾 保存</span>
    <span
      style="cursor: pointer; text-decoration: underline; opacity: 0.8;"
      on:click={() => dispatch('run')}
    >▶ 运行</span>
  </div>
</div>
