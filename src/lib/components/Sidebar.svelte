<script lang="ts">
  import { type PanelType, activePanel } from '$lib/stores/index';
  import ClipboardIcon from '$lib/icons/ClipboardIcon.svelte';
  import TodoIcon from '$lib/icons/TodoIcon.svelte';
  import BulbIcon from '$lib/icons/BulbIcon.svelte';
  import TimerIcon from '$lib/icons/TimerIcon.svelte';
  import MusicIcon from '$lib/icons/MusicIcon.svelte';

  let { currentPanel = $bindable() }: { currentPanel: PanelType } = $props();

  const navItems: { id: PanelType; label: string; shortcut: string; color: string }[] = [
    { id: 'clipboard', label: '剪贴板', shortcut: 'Alt+V', color: 'var(--color-clipboard)' },
    { id: 'todo',      label: '待办',   shortcut: 'Alt+D', color: 'var(--color-todo)' },
    { id: 'note',      label: '闪念',   shortcut: 'Alt+N', color: 'var(--color-note)' },
    { id: 'timer',     label: '番茄钟', shortcut: 'Alt+T', color: 'var(--color-timer)' },
    { id: 'music',     label: '音乐',   shortcut: '—',     color: 'var(--color-snippet)' },
  ];

  function switchPanel(id: PanelType) {
    currentPanel = id;
    activePanel.switchTo(id);
  }
</script>

<nav class="glass-sidebar w-14 flex flex-col items-center py-3 gap-1.5">
  {#each navItems as item}
    <button
      onclick={() => switchPanel(item.id)}
      class="sidebar-btn w-10 h-10 flex items-center justify-content-center tooltip tooltip-right {currentPanel === item.id ? 'active' : ''}"
      data-tip="{item.label} ({item.shortcut})"
      style="display: flex; align-items: center; justify-content: center;"
    >
      {#if item.id === 'clipboard'}
        <ClipboardIcon size={19} color={currentPanel === item.id ? 'white' : item.color} />
      {:else if item.id === 'todo'}
        <TodoIcon size={19} color={currentPanel === item.id ? 'white' : item.color} />
      {:else if item.id === 'note'}
        <BulbIcon size={19} color={currentPanel === item.id ? 'white' : item.color} />
      {:else if item.id === 'timer'}
        <TimerIcon size={19} color={currentPanel === item.id ? 'white' : item.color} />
      {:else if item.id === 'music'}
        <MusicIcon size={19} color={currentPanel === item.id ? 'white' : item.color} />
      {/if}
    </button>
  {/each}
</nav>
