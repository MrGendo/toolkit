<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { invoke } from '@tauri-apps/api/core';
  import { themeMode, type PanelType } from '$lib/stores/index';
  import ToolkitIcon from '$lib/icons/ToolkitIcon.svelte';
  import MinimizeIcon from '$lib/icons/MinimizeIcon.svelte';
  import CloseIcon from '$lib/icons/CloseIcon.svelte';
  import SunIcon from '$lib/icons/SunIcon.svelte';
  import MoonIcon from '$lib/icons/MoonIcon.svelte';

  let { currentPanel = $bindable() }: { currentPanel: PanelType } = $props();

  const panelNames: Record<PanelType, string> = {
    clipboard: '剪贴板',
    todo: '待办清单',
    note: '闪念笔记',
    timer: '番茄钟',
    music: '音乐',
  };

  let isDark = $state(false);

  // Observe theme changes
  const observer = new MutationObserver(() => {
    isDark = document.documentElement.getAttribute('data-theme') === 'dark';
  });
  observer.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });

  async function minimize() {
    await getCurrentWindow().hide();
  }

  async function closeToTray() {
    await getCurrentWindow().hide();
  }

  async function quit() {
    await invoke('quit_app');
  }

  async function toggleTheme() {
    themeMode.toggle();
    const current: string = document.documentElement.getAttribute('data-theme') === 'dark' ? 'dark' : 'light';
    await invoke('save_setting', { key: 'theme_mode', value: current });
  }

  // 关键：用 startDragging() 替代 -webkit-app-region: drag。
  // JS 先收到 mousedown → App.svelte 设 suppressBlur=true → 再启动原生拖动。
  // 按钮、链接、输入框等不触发拖动（按 closest 判断）。
  function handleTitleBarMouseDown(e: MouseEvent) {
    if (e.button !== 0) return; // 只处理左键
    const target = e.target as HTMLElement | null;
    if (!target) return;
    // 落在交互元素上 → 不拖动
    if (target.closest('button, .btn, a, input, textarea, select, [data-no-drag]')) return;
    e.preventDefault();
    getCurrentWindow().startDragging();
  }
</script>

<div
  class="titlebar glass-panel-light flex items-center justify-between px-4"
  style="border-radius: var(--window-radius) var(--window-radius) 0 0;"
  onmousedown={handleTitleBarMouseDown}
>
  <div class="flex items-center gap-2.5">
    <div class="w-6 h-6 rounded-md flex items-center justify-center"
         style="background: linear-gradient(135deg, #6366f1, #8b5cf6);">
      <ToolkitIcon size={13} color="white" />
    </div>
    <span class="text-xs font-semibold tracking-wide opacity-50">Lightweight Toolkit</span>
      <span class="text-xs opacity-25">/</span>
      <span class="text-xs opacity-60">{panelNames[currentPanel]}</span>
  </div>
  <div class="flex items-center gap-0.5">
    <button
      onclick={toggleTheme}
      class="btn btn-ghost btn-xs btn-circle opacity-40 hover:opacity-100 transition-opacity"
      title={isDark ? '切换亮色' : '切换暗色'}
    >
      {#if isDark}
        <SunIcon size={14} />
      {:else}
        <MoonIcon size={14} />
      {/if}
    </button>
    <button
      onclick={minimize}
      class="btn btn-ghost btn-xs btn-circle opacity-40 hover:opacity-100 transition-opacity"
      title="隐藏 (Esc)"
    >
      <MinimizeIcon size={14} />
    </button>
    <button
      onclick={closeToTray}
      class="btn btn-ghost btn-xs btn-circle opacity-40 hover:opacity-100 hover:bg-error/20 transition-opacity"
      title="隐藏到托盘 (Esc)"
    >
      <CloseIcon size={14} />
    </button>
  </div>
</div>
