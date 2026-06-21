<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import { showFindReplace, showHelp, showSettings, openTabs } from '../lib/store';

  const dispatch = createEventDispatcher<{ action: string }>();
  let openMenu: string | null = null;

  function toggleMenu(name: string) {
    openMenu = openMenu === name ? null : name;
  }

  function closeAllMenus() {
    openMenu = null;
  }

  function menuAction(action: string) {
    closeAllMenus();
    dispatch('action', action);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.ctrlKey || e.metaKey) {
      switch (e.key.toLowerCase()) {
        case 'n': e.preventDefault(); menuAction('new'); break;
        case 'o': e.preventDefault(); menuAction('open'); break;
        case 's': e.preventDefault(); e.shiftKey ? menuAction('saveAs') : menuAction('save'); break;
        case 'f': e.preventDefault(); menuAction('find'); break;
      }
    }
  }
</script>

<svelte:window on:keydown={handleKeydown} on:click={closeAllMenus} />

<div class="menu-bar">
  <!-- CH+ (app menu — mirrors macOS app-name menu) -->
  <div class="menu-item" class:open={openMenu === 'chplus'}
    on:click|stopPropagation={() => toggleMenu('chplus')}
    on:mouseenter={() => openMenu && (openMenu = 'chplus')}
  >
    CH+
    <div class="menu-dropdown" class:visible={openMenu === 'chplus'} on:click|stopPropagation>
      <div class="menu-dropdown-item" on:click={() => menuAction('about')}>
        <span>关于 CH+</span>
      </div>
      <div class="menu-separator"></div>
      <div class="menu-dropdown-item" on:click={() => menuAction('settings')}>
        <span>设置...</span>
        <span class="shortcut">⌘,</span>
      </div>
      <div class="menu-separator"></div>
      <div class="menu-dropdown-item" on:click={() => menuAction('exit')}>
        <span>退出</span>
        <span class="shortcut">⌘Q</span>
      </div>
    </div>
  </div>

  <!-- 文件 -->
  <div class="menu-item" class:open={openMenu === 'file'}
    on:click|stopPropagation={() => toggleMenu('file')}
    on:mouseenter={() => openMenu && (openMenu = 'file')}
  >
    文件(F)
    <div class="menu-dropdown" class:visible={openMenu === 'file'} on:click|stopPropagation>
      <div class="menu-dropdown-item" on:click={() => menuAction('new')}>
        <span>新建(N)</span>
        <span class="shortcut">Ctrl+N</span>
      </div>
      <div class="menu-dropdown-item" on:click={() => menuAction('open')}>
        <span>打开(O)</span>
        <span class="shortcut">Ctrl+O</span>
      </div>
      <div class="menu-separator"></div>
      <div class="menu-dropdown-item" on:click={() => menuAction('closeWindow')}>
        <span>关闭窗口</span>
        <span class="shortcut">⌘W</span>
      </div>
      <div class="menu-separator"></div>
      <div class="menu-dropdown-item" on:click={() => menuAction('save')}>
        <span>保存(S)</span>
        <span class="shortcut">Ctrl+S</span>
      </div>
      <div class="menu-dropdown-item" on:click={() => menuAction('saveAs')}>
        <span>另存为(A)</span>
        <span class="shortcut">Ctrl+Shift+S</span>
      </div>
    </div>
  </div>

  <!-- 编辑 -->
  <div class="menu-item" class:open={openMenu === 'edit'}
    on:click|stopPropagation={() => toggleMenu('edit')}
    on:mouseenter={() => openMenu && (openMenu = 'edit')}
  >
    编辑(E)
    <div class="menu-dropdown" class:visible={openMenu === 'edit'} on:click|stopPropagation>
      <div class="menu-dropdown-item" on:click={() => menuAction('find')}>
        <span>查找(F)</span>
        <span class="shortcut">Ctrl+F</span>
      </div>
      <div class="menu-dropdown-item">
        <span>替换(R)</span>
        <span class="shortcut">Ctrl+H</span>
      </div>
    </div>
  </div>

  <!-- 运行 -->
  <div class="menu-item" class:open={openMenu === 'run'}
    on:click|stopPropagation={() => toggleMenu('run')}
    on:mouseenter={() => openMenu && (openMenu = 'run')}
  >
    运行(R)
    <div class="menu-dropdown" class:visible={openMenu === 'run'} on:click|stopPropagation>
      <div class="menu-dropdown-item" on:click={() => menuAction('run')}>
        <span>运行当前文件</span>
        <span class="shortcut">F5</span>
      </div>
    </div>
  </div>

  <!-- 帮助 -->
  <div class="menu-item" class:open={openMenu === 'help'}
    on:click|stopPropagation={() => toggleMenu('help')}
    on:mouseenter={() => openMenu && (openMenu = 'help')}
  >
    帮助(H)
    <div class="menu-dropdown" class:visible={openMenu === 'help'} on:click|stopPropagation>
      <div class="menu-dropdown-item" on:click={() => menuAction('help')}>
        <span>CH+ 帮助</span>
        <span class="shortcut">F1</span>
      </div>
    </div>
  </div>

  <!-- Spacer -->
  <div style="flex:1"></div>

  <!-- Quick actions -->
  <button class="menu-item" on:click={() => menuAction('run')} title="运行 (F5)">▶ 运行</button>
  <button class="menu-item" on:click={() => menuAction('settings')} title="设置">⚙</button>
</div>

<style>
  .menu-dropdown {
    display: none;
  }
  .menu-dropdown.visible {
    display: block;
  }
</style>
