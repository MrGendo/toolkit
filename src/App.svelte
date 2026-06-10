<script lang="ts">
  import { onMount } from 'svelte';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { invoke } from '@tauri-apps/api/core';
  import { activePanel, toasts, themeMode, type PanelType } from '$lib/stores/index';

  import TitleBar from '$lib/components/TitleBar.svelte';
  import Sidebar from '$lib/components/Sidebar.svelte';
  import ClipboardPanel from '$lib/components/ClipboardPanel.svelte';
  import TodoPanel from '$lib/components/TodoPanel.svelte';
  import NotePanel from '$lib/components/NotePanel.svelte';
  import TimerPanel from '$lib/components/TimerPanel.svelte';
  import MusicPanel from '$lib/components/MusicPanel.svelte';
  import ToastContainer from '$lib/components/ToastContainer.svelte';

  let currentPanel = $state<PanelType>('clipboard');
  let unsubscribers: UnlistenFn[] = [];
  let windowReady = false;
  // 标题栏 mousedown 调用 startDragging() 后，OS 启动拖动会让窗口短暂失焦，
  // 此标志抑制那段时间内的 blur-hide。
  let suppressBlur = false;
  let suppressBlurTimer: ReturnType<typeof setTimeout> | null = null;

  activePanel.subscribe((v) => (currentPanel = v));

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      getCurrentWindow().hide();
    }
    if (e.ctrlKey && e.key >= '1' && e.key <= '5') {
      e.preventDefault();
      const panels: PanelType[] = ['clipboard', 'todo', 'note', 'timer', 'music'];
      activePanel.switchTo(panels[parseInt(e.key) - 1]);
    }
  }

  // 任何窗口内的按下都抑制 blur —— 保险措施，配合 TitleBar 的 startDragging()。
  // 原理：blur 触发条件是窗口失焦，而失焦只可能因"用户点击窗口外"。
  // 如果 mousedown 落在窗口内，紧跟的 blur 必然不是用户主动切出去（而是拖动机制导致）。
  function handleWindowMouseDown() {
    suppressBlur = true;
    if (suppressBlurTimer) clearTimeout(suppressBlurTimer);
    suppressBlurTimer = setTimeout(() => { suppressBlur = false; }, 2000);
  }

  function handleWindowMouseUp() {
    if (suppressBlurTimer) {
      clearTimeout(suppressBlurTimer);
      suppressBlurTimer = null;
    }
    setTimeout(() => { suppressBlur = false; }, 150);
  }

  onMount(async () => {
    // Show window FIRST, before any other async work that might fail
    try {
      await getCurrentWindow().show();
      await getCurrentWindow().setFocus();
    } catch (e) {
      console.error('Failed to show window:', e);
    }

    // Then set up everything else (each in its own try/catch)
    try {
      const saved = await invoke<string | null>('get_setting', { key: 'theme_mode' });
      themeMode.init((saved as any) || 'system');
    } catch (e) {
      console.error('Failed to load theme:', e);
    }

    try {
      const unsub1 = await listen<string>('switch-panel', (event) => {
        activePanel.switchTo(event.payload as PanelType);
      });

      const unsub2 = await listen('tauri://blur', () => {
        if (windowReady && !suppressBlur) {
          getCurrentWindow().hide();
        }
      });

      // 拖动结束后窗口会重新获得焦点，此时清除抑制
      const unsubFocus = await listen('tauri://focus', () => {
        if (suppressBlurTimer) {
          clearTimeout(suppressBlurTimer);
          suppressBlurTimer = null;
        }
        setTimeout(() => { suppressBlur = false; }, 50);
      });

      const unsub3 = await listen('show-window', async () => {
        windowReady = false;
        await getCurrentWindow().show();
        await getCurrentWindow().setFocus();
        setTimeout(() => { windowReady = true; }, 300);
      });

      unsubscribers.push(unsub1, unsub2, unsub3, unsubFocus);
    } catch (e) {
      console.error('Failed to register listeners:', e);
    }

    // Enable blur-to-hide after a delay so window isn't hidden immediately on launch
    setTimeout(() => { windowReady = true; }, 800);
  });

  $effect(() => {
    return () => {
      unsubscribers.forEach((u) => u());
    };
  });
</script>

<svelte:window
  onkeydown={handleKeydown}
  onmousedown={handleWindowMouseDown}
  onmouseup={handleWindowMouseUp}
/>

<div class="glass-panel window-appear flex flex-col h-screen overflow-hidden"
     style="border-radius: var(--window-radius);">
  <TitleBar bind:currentPanel />
  <div class="flex flex-1 overflow-hidden">
    <Sidebar bind:currentPanel />
    <div class="flex-1 overflow-hidden">
      {#if currentPanel === 'clipboard'}
        <ClipboardPanel />
      {:else if currentPanel === 'todo'}
        <TodoPanel />
      {:else if currentPanel === 'note'}
        <NotePanel />
      {:else if currentPanel === 'timer'}
        <TimerPanel />
      {:else if currentPanel === 'music'}
        <MusicPanel />
      {/if}
    </div>
  </div>
  <ToastContainer />
</div>
