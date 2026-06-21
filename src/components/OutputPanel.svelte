<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import { outputText } from '../lib/store';

  const dispatch = createEventDispatcher();

  function clearOutput() {
    outputText.set('');
  }
</script>

<div class="ide-output" style={$$props.style || ''}>
  <div class="output-toolbar">
    输出
    <button on:click={clearOutput}>🗑 清除</button>
  </div>
  <div class="output-content">
    {#if $outputText}
      {$outputText}
    {:else}
      <span style="color: var(--text-secondary);">运行程序后将在此显示输出...</span>
    {/if}
  </div>
</div>
