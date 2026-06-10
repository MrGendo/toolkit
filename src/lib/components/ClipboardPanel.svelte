<script lang="ts">
  import { onMount } from 'svelte';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';
  import { invoke } from '@tauri-apps/api/core';
  import { clipboard, hideWindow, type ClipItem } from '$lib/utils/tauri';
  import { fuzzyMatch, contentPreview, formatDate, typeBadge } from '$lib/utils/fuzzy';
  import { toasts } from '$lib/stores/index';
  import SearchIcon from '$lib/icons/SearchIcon.svelte';
  import TrashIcon from '$lib/icons/TrashIcon.svelte';
  import ClipboardIcon from '$lib/icons/ClipboardIcon.svelte';
  import PinIcon from '$lib/icons/PinIcon.svelte';
  import CloseIcon from '$lib/icons/CloseIcon.svelte';
  import CopyIcon from '$lib/icons/CopyIcon.svelte';
  import FolderIcon from '$lib/icons/FolderIcon.svelte';

  let items = $state<ClipItem[]>([]);
  let query = $state('');
  let loading = $state(false);
  let selectedIdx = $state(0);
  let unsub: UnlistenFn | null = null;
  // 退出时是否清空剪贴板历史，默认开
  let clearOnExit = $state(true);
  // tab：文本 / 图片
  type Tab = 'text' | 'image';
  let activeTab = $state<Tab>('text');
  // 图片预览
  let previewItem = $state<ClipItem | null>(null);
  let previewSrc = $state<string | null>(null);

  let filtered = $derived.by(() => {
    // 先按 tab 过滤
    let byTab: ClipItem[];
    if (activeTab === 'image') {
      byTab = items.filter((i) => i.content_type === 'image' && i.image_path);
    } else {
      byTab = items.filter((i) => !(i.content_type === 'image' && i.image_path));
    }
    // 文本 tab 才支持搜索（图片无文本可搜）
    if (activeTab === 'text' && query.length >= 2) {
      return byTab.filter((i) => fuzzyMatch(query, i.text_content || ''));
    }
    return byTab;
  });

  // Reset selection when query or items change (side effect, not inside $derived)
  $effect(() => {
    query;
    items.length;
    selectedIdx = 0;
  });

  async function loadItems() {
    loading = true;
    try { items = await clipboard.list(100); } catch (e) { console.error(e); }
    loading = false;
  }

  async function handleSearch() {
    if (query.length >= 2) {
      try { items = await clipboard.search(query); } catch { /* fallback fuzzy */ }
    } else { await loadItems(); }
  }

  async function pasteItem(item: ClipItem) {
    try { await clipboard.write(item.id); toasts.show('已复制到剪贴板', 'success'); await hideWindow(); }
    catch (e) { toasts.show(`复制失败: ${e}`, 'error'); }
  }

  async function deleteItem(item: ClipItem, e: MouseEvent) {
    e.stopPropagation();
    try { await clipboard.delete(item.id); items = items.filter((i) => i.id !== item.id); toasts.show('已删除', 'info'); }
    catch { toasts.show('删除失败', 'error'); }
  }

  async function togglePin(item: ClipItem, e: MouseEvent) {
    e.stopPropagation();
    try {
      const pinned = await clipboard.togglePin(item.id);
      items = items.map((i) => i.id === item.id ? { ...i, pinned } : i);
      toasts.show(pinned ? '已置顶' : '已取消置顶', 'info');
    } catch { toasts.show('操作失败', 'error'); }
  }

  async function clearAll() {
    try { await clipboard.clear(); await loadItems(); toasts.show('已清空', 'success'); }
    catch { toasts.show('清空失败', 'error'); }
  }

  async function toggleClearOnExit() {
    clearOnExit = !clearOnExit;
    try {
      await invoke('save_setting', { key: 'clear_on_exit', value: clearOnExit ? 'true' : 'false' });
      toasts.show(clearOnExit ? '已开启：退出时清空' : '已关闭：退出时保留', 'info');
    } catch (e) {
      // 保存失败，回滚状态
      clearOnExit = !clearOnExit;
      toasts.show('保存失败', 'error');
    }
  }

  // 懒加载图片：进入视口后才请求 base64 缩略图
  // 单例缓存（按 id），避免来回滚动反复请求
  const imageCache = new Map<number, string>();
  async function loadImage(id: number): Promise<string | null> {
    if (imageCache.has(id)) return imageCache.get(id)!;
    try {
      const dataUrl = await clipboard.readImage(id);
      if (dataUrl) {
        imageCache.set(id, dataUrl);
        return dataUrl;
      }
    } catch (e) {
      console.error('loadImage failed:', e);
    }
    return null;
  }

  /**
   * Svelte action：图片元素进入视口时填充 src，离开/销毁时 disconnect。
   * 用法：<img use:lazyImage={{ id, fallback }}>
   */
   function lazyImage(node: HTMLImageElement, params: { id: number }) {
    let cancelled = false;
    const observer = new IntersectionObserver(async (entries) => {
      if (entries[0].isIntersecting) {
        const dataUrl = await loadImage(params.id);
        if (!cancelled && dataUrl) {
          node.src = dataUrl;
        }
        observer.disconnect();
      }
    }, { rootMargin: '100px' });
    observer.observe(node);
    return {
      destroy() {
        cancelled = true;
        observer.disconnect();
      },
    };
  }

  // 当 items 改变（新条目进来），清掉过期的缓存条目以释放内存
  function pruneImageCache(currentItems: ClipItem[]) {
    const validIds = new Set(currentItems.map((i) => i.id));
    for (const id of imageCache.keys()) {
      if (!validIds.has(id)) imageCache.delete(id);
    }
  }
  $effect(() => { items; pruneImageCache(items); });

  // 切 tab 时重置选中
  $effect(() => { activeTab; selectedIdx = 0; query = ''; });

  // 图片预览
  async function openImagePreview(item: ClipItem) {
    const expectedId = item.id;
    previewItem = item;
    previewSrc = null; // 先清空，loading 期间显示 spinner
    const dataUrl = await loadImage(item.id);
    // 防竞态：用户期间切到别的预览/关闭了，不要覆盖
    if (previewItem?.id === expectedId) {
      previewSrc = dataUrl;
    }
  }

  function closePreview() {
    previewItem = null;
    previewSrc = null;
  }

  // 预览打开时，用 capture 阶段拦截 Escape，避免 App.svelte 的全局 Escape → hide 误触发
  $effect(() => {
    if (!previewItem) return;
    const handler = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        e.stopPropagation();
        closePreview();
      }
    };
    window.addEventListener('keydown', handler, { capture: true });
    return () => window.removeEventListener('keydown', handler, { capture: true });
  });

  async function copyFromPreview() {
    if (!previewItem) return;
    try {
      await clipboard.write(previewItem.id);
      toasts.show('已复制到剪贴板', 'success');
    } catch (e) {
      toasts.show('复制失败', 'error');
    }
  }

  // 复制图片在磁盘上的绝对路径（方便用户粘贴到其他工具/资源管理器）
  async function copyImagePath(item: ClipItem) {
    if (!item.image_path) return;
    try {
      await navigator.clipboard.writeText(item.image_path);
      toasts.show('已复制图片路径', 'success');
    } catch {
      // fallback：Tauri clipboard 插件
      try {
        const { writeText } = await import('@tauri-apps/plugin-clipboard-manager');
        await writeText(item.image_path);
        toasts.show('已复制图片路径', 'success');
      } catch {
        toasts.show('复制路径失败', 'error');
      }
    }
  }

  // 点击 list-item：文本 → 复制+隐藏；图片 → 打开预览
  function handleItemClick(item: ClipItem) {
    if (item.content_type === 'image' && item.image_path) {
      openImagePreview(item);
    } else {
      pasteItem(item);
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    // 预览 modal 打开时，Escape 关闭，其他键忽略
    if (previewItem) {
      if (e.key === 'Escape') { e.preventDefault(); closePreview(); }
      return;
    }
    if (e.key === 'ArrowDown') { e.preventDefault(); selectedIdx = Math.min(selectedIdx + 1, filtered.length - 1); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); selectedIdx = Math.max(selectedIdx - 1, 0); }
    else if (e.key === 'Enter' && filtered[selectedIdx]) {
      if (activeTab === 'image') {
        openImagePreview(filtered[selectedIdx]);
      } else {
        pasteItem(filtered[selectedIdx]);
      }
    }
  }

  onMount(async () => {
    await loadItems();
    unsub = await listen('clipboard-updated', () => loadItems());
    // 读取"退出时清空"设置，默认开
    try {
      const v = await invoke<string | null>('get_setting', { key: 'clear_on_exit' });
      clearOnExit = v !== 'false';
    } catch { /* 用默认值 */ }
  });

  $effect(() => { return () => { unsub?.(); }; });
</script>

<div class="flex flex-col h-full panel-enter">
  <!-- Tab + Search bar -->
  <div class="p-3 border-b border-base-300/20">
    <div class="flex items-center gap-2">
      <!-- Tabs -->
      <div role="tablist" class="tabs tabs-boxed bg-base-200/40 flex-shrink-0">
        <a
          role="tab"
          class="tab tab-sm {activeTab === 'text' ? 'tab-active' : ''}"
          onclick={() => activeTab = 'text'}
        >文本</a>
        <a
          role="tab"
          class="tab tab-sm {activeTab === 'image' ? 'tab-active' : ''}"
          onclick={() => activeTab = 'image'}
        >图片</a>
      </div>
      <!-- Search bar (仅文本 tab 显示) -->
      {#if activeTab === 'text'}
        <div class="search-glass flex items-center gap-2 px-3 py-1.5 flex-1">
          <SearchIcon size={15} color="oklch(0.5 0 0 / 0.5)" />
          <input
            type="text"
            bind:value={query}
            oninput={handleSearch}
            onkeydown={handleKeydown}
            placeholder="搜索剪贴板历史..."
            class="flex-1 bg-transparent outline-none text-sm"
          />
          <button onclick={clearAll} class="btn btn-xs btn-ghost btn-circle opacity-40 hover:opacity-100" title="清空">
            <TrashIcon size={14} />
          </button>
        </div>
      {:else}
        <div class="flex-1"></div>
        <button onclick={clearAll} class="btn btn-xs btn-ghost btn-circle opacity-40 hover:opacity-100" title="清空所有图片">
          <TrashIcon size={14} />
        </button>
      {/if}
    </div>
  </div>

  <!-- Items list -->
  <div class="flex-1 overflow-y-auto">
    {#if loading}
      <div class="flex justify-center py-8"><span class="loading loading-spinner loading-sm"></span></div>
    {:else if filtered.length === 0}
      <div class="text-center py-10 opacity-60">
        <ClipboardIcon size={32} color="var(--color-clipboard)" />
        <p class="text-sm mt-3">{activeTab === 'image' ? '暂无图片记录' : (query ? '未找到匹配项' : '暂无剪贴板记录')}</p>
      </div>
    {:else if activeTab === 'image'}
      <!-- 图片网格 -->
      <div class="grid grid-cols-3 gap-2 p-3">
        {#each filtered as item, i (item.id)}
          <div
            class="relative aspect-square rounded-lg overflow-hidden cursor-pointer group bg-base-300/30 border {i === selectedIdx ? 'ring-2 ring-primary' : 'border-base-300/20'}"
            role="button" tabindex="0"
            onclick={() => handleItemClick(item)}
            onkeydown={(e) => e.key === 'Enter' && handleItemClick(item)}
          >
            <img
              use:lazyImage={{ id: item.id }}
              alt=""
              class="w-full h-full object-cover transition-transform group-hover:scale-105"
              loading="lazy"
            />
            <!-- 浮层信息 -->
            <div class="absolute inset-x-0 bottom-0 p-1.5 bg-gradient-to-t from-black/70 to-transparent opacity-0 group-hover:opacity-100 transition-opacity">
              <div class="flex items-center justify-between">
                <span class="text-[10px] text-white/80 truncate">{formatDate(item.created_at)}</span>
                <div class="flex gap-0.5">
                  <button class="btn btn-xs btn-circle bg-white/20 hover:bg-white/30 border-none"
                          onclick={(e) => { e.stopPropagation(); copyImagePath(item); }}
                          title="复制图片路径">
                    <FolderIcon size={10} color="white" />
                  </button>
                  <button class="btn btn-xs btn-circle bg-white/20 hover:bg-white/30 border-none"
                          onclick={(e) => { e.stopPropagation(); togglePin(item, e); }}
                          title={item.pinned ? '取消置顶' : '置顶'}>
                    <PinIcon size={10} color={item.pinned ? '#fbbf24' : 'white'} />
                  </button>
                  <button class="btn btn-xs btn-circle bg-white/20 hover:bg-red-500/70 border-none"
                          onclick={(e) => deleteItem(item, e)}
                          title="删除">
                    <CloseIcon size={10} color="white" />
                  </button>
                </div>
              </div>
            </div>
            {#if item.pinned}
              <div class="absolute top-1 left-1">
                <PinIcon size={10} color="#fbbf24" />
              </div>
            {/if}
          </div>
        {/each}
      </div>
    {:else}
      {#each filtered as item, i (item.id)}
        <div
          class="list-item flex items-center gap-3 group {i === selectedIdx ? 'active' : ''}"
          role="button" tabindex="0"
          onclick={() => handleItemClick(item)}
          onkeydown={(e) => e.key === 'Enter' && handleItemClick(item)}
        >
          <!-- 文字内容（凸显，占满中间空间） -->
          <div class="flex-1 min-w-0 py-1">
            <p class="text-[15px] leading-snug font-medium truncate">{contentPreview(item.text_content)}</p>
            <div class="flex items-center gap-2 mt-1">
              {#if item.content_type !== 'text'}
                <span class="badge-module {typeBadge(item.content_type)}">{item.content_type}</span>
              {/if}
              <span class="text-[11px] opacity-50">{formatDate(item.created_at)}</span>
              {#if item.pinned}<PinIcon size={10} color="var(--color-clipboard)" />{/if}
            </div>
          </div>

          <!-- 右侧：复制按钮（凸显）+ pin/delete（hover 才出） -->
          <div class="flex items-center gap-0.5 flex-shrink-0 pr-1">
            <button
              onclick={(e) => { e.stopPropagation(); pasteItem(item); }}
              class="btn btn-xs btn-circle bg-primary/15 hover:bg-primary text-primary hover:text-white transition-colors"
              title="复制到剪贴板"
            >
              <CopyIcon size={13} color="currentColor" />
            </button>
            <div class="flex gap-0.5 opacity-0 group-hover:opacity-100 transition-opacity">
              <button class="btn btn-xs btn-ghost btn-circle" onclick={(e) => togglePin(item, e)}
                      title={item.pinned ? '取消置顶' : '置顶'}>
                <PinIcon size={13} color={item.pinned ? 'var(--color-clipboard)' : 'currentColor'} />
              </button>
              <button class="btn btn-xs btn-ghost btn-circle hover:text-error" onclick={(e) => deleteItem(item, e)} title="删除">
                <CloseIcon size={13} />
              </button>
            </div>
          </div>
        </div>
      {/each}
    {/if}
  </div>

  <!-- Footer -->
  <div class="px-3 py-2 border-t border-base-300/20 flex items-center justify-between">
    <span class="text-xs opacity-40">
      {filtered.length} 条 · ↑↓ 导航 · Enter {activeTab === 'image' ? '查看' : '粘贴'}
    </span>
    <button
      onclick={toggleClearOnExit}
      class="text-xs opacity-50 hover:opacity-100 transition-opacity flex items-center gap-1"
      title={clearOnExit ? '退出时清空历史（点击关闭）' : '退出时保留历史（点击开启）'}
    >
      <span class={clearOnExit ? 'text-primary' : ''}>退出清空</span>
      <span class="inline-block w-6 h-3 rounded-full transition-colors {clearOnExit ? 'bg-primary/60' : 'bg-base-300/40'}">
        <span class="inline-block w-2.5 h-2.5 rounded-full bg-white transition-transform {clearOnExit ? 'translate-x-3.5' : 'translate-x-0.5'} translate-y-0.25"></span>
      </span>
    </button>
  </div>

  <!-- 图片预览 modal -->
  {#if previewItem}
    <div
      class="fixed inset-0 z-50 bg-black/80 flex items-center justify-center modal-overlay p-4"
      onclick={closePreview}
      role="dialog"
      aria-modal="true"
    >
      <div
        class="relative max-w-full max-h-full flex flex-col items-center modal-content"
        onclick={(e) => e.stopPropagation()}
      >
        {#if previewSrc}
          <img
            src={previewSrc}
            alt="预览"
            class="max-w-[560px] max-h-[420px] object-contain rounded-lg shadow-2xl"
          />
        {:else}
          <div class="w-[320px] h-[240px] flex items-center justify-center bg-base-200/20 rounded-lg">
            <span class="loading loading-spinner"></span>
          </div>
        {/if}
        <!-- 工具栏 -->
        <div class="mt-3 flex items-center gap-2">
          <button
            onclick={copyFromPreview}
            class="btn btn-sm btn-primary"
          >
            <CopyIcon size={14} color="white" />
            复制
          </button>
          <button
            onclick={() => copyImagePath(previewItem!)}
            class="btn btn-sm btn-ghost"
            title="复制图片在磁盘上的路径"
          >
            <FolderIcon size={14} />
            复制路径
          </button>
          <button
            onclick={closePreview}
            class="btn btn-sm btn-ghost"
          >
            <CloseIcon size={14} />
            关闭 (Esc)
          </button>
          {#if previewItem.pinned}
            <span class="badge badge-warning badge-sm gap-1 ml-2">
              <PinIcon size={10} color="white" />
              已置顶
            </span>
          {/if}
        </div>
      </div>
    </div>
  {/if}
</div>
