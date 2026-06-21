<script lang="ts">
  import { createEventDispatcher, onMount } from 'svelte';
  import { keywords, helpKeyword } from '../lib/store';
  import type { KeywordInfo } from '../lib/types';

  const dispatch = createEventDispatcher<{ close: void }>();

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') dispatch('close');
  }

  let searchText = '';
  let filteredKeywords: KeywordInfo[] = [];
  let selectedKeyword: KeywordInfo | null = null;

  $: {
    if (searchText) {
      filteredKeywords = $keywords.filter(k =>
        k.keyword.includes(searchText) || k.category.includes(searchText)
      );
    } else {
      filteredKeywords = $keywords;
    }
  }

  $: if ($helpKeyword) {
    const found = $keywords.find(k => k.keyword === $helpKeyword);
    if (found) {
      selectedKeyword = found;
      searchText = found.keyword;
    }
  }

  const categoryLabels: Record<string, string> = {
    'type-def': '类型与定义',
    'type': '数据类型',
    'control': '流程控制',
    'io': '输入输出',
    'operator': '运算符',
    'literal': '字面值',
    'struct': '结构体',
    'math': '数学函数库',
    'sys': '系统函数库',
    'net': '网络通信库',
    'registry': '注册表操作库',
  };

  function getCategoryLabel(cat: string): string {
    return categoryLabels[cat] || cat;
  }
</script>

<svelte:window on:keydown={handleKeydown} />

<div class="dialog-backdrop" on:click={() => dispatch('close')}>
  <div class="dialog-box" style="width: 700px; height: 80vh;" on:click|stopPropagation>
    <div class="dialog-title">
      CH+ 帮助
      <button on:click={() => dispatch('close')}>×</button>
    </div>
    <div class="dialog-body" style="display: flex; gap: 12px; padding: 0;">
      <!-- Keyword list -->
      <div style="width: 220px; flex-shrink: 0; border-right: 1px solid var(--border); padding: 12px; overflow-y: auto;">
        <input
          class="ide-input"
          placeholder="搜索关键字..."
          bind:value={searchText}
          style="width: 100%; margin-bottom: 8px;"
        />
        <div style="display: flex; flex-direction: column; gap: 1px;">
          {#each filteredKeywords as kw (kw.keyword)}
            <div
              style="padding: 4px 8px; cursor: pointer; border-radius: 3px; font-size: 12px;
                     {selectedKeyword?.keyword === kw.keyword ? 'background: var(--primary); color: white;' : 'background: transparent;'}"
              on:click={() => { selectedKeyword = kw; helpKeyword.set(''); }}
              on:mouseenter={(e) => { if (selectedKeyword?.keyword !== kw.keyword) e.currentTarget.style.background = 'var(--surface-hover)'; }}
              on:mouseleave={(e) => { if (selectedKeyword?.keyword !== kw.keyword) e.currentTarget.style.background = 'transparent'; }}
            >
              <div style="font-weight: 500;">{kw.keyword}</div>
              <div style="font-size: 10px; opacity: 0.6;">{getCategoryLabel(kw.category)}</div>
            </div>
          {/each}
        </div>
      </div>

      <!-- Detail -->
      <div style="flex: 1; padding: 16px; overflow-y: auto; user-select: text;">
        {#if selectedKeyword}
          <div class="help-content">
            <h2>{selectedKeyword.keyword}</h2>
            <p style="color: var(--text-secondary); font-size: 12px; margin-bottom: 12px;">
              分类: {getCategoryLabel(selectedKeyword.category)}
            </p>
            {#each selectedKeyword.doc.split('\n') as line}
              {#if line.startsWith('语法：')}
                <h3>语法</h3>
                <pre>{line.slice(3)}</pre>
              {:else if line.startsWith('示例：')}
                <h3>示例</h3>
                <pre>{line.slice(3)}</pre>
              {:else if line.trim() === ''}
                <br />
              {:else}
                <p>{line}</p>
              {/if}
            {/each}
          </div>
        {:else}
          <div style="display: flex; flex-direction: column; align-items: center; justify-content: center; height: 100%; color: var(--text-secondary); gap: 8px;">
            <div style="font-size: 48px; opacity: 0.3;">📖</div>
            <div>选择一个关键字查看帮助文档</div>
            <div style="font-size: 12px;">共 {$keywords.length} 个关键字和函数</div>
          </div>
        {/if}
      </div>
    </div>
    <div class="dialog-footer">
      <button class="ide-btn" on:click={() => dispatch('close')}>关闭</button>
    </div>
  </div>
</div>
