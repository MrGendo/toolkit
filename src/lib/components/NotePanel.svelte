<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { notes, type FlashNote } from '$lib/utils/tauri';
  import { truncate, formatDate } from '$lib/utils/fuzzy';
  import { toasts } from '$lib/stores/index';
  import BulbIcon from '$lib/icons/BulbIcon.svelte';
  import SearchIcon from '$lib/icons/SearchIcon.svelte';
  import ExportIcon from '$lib/icons/ExportIcon.svelte';
  import CloseIcon from '$lib/icons/CloseIcon.svelte';
  import TrashIcon from '$lib/icons/TrashIcon.svelte';

  let noteList = $state<FlashNote[]>([]);
  let content = $state('');
  let tags = $state('');
  let query = $state('');
  let apiEndpoint = $state('');
  let apiToken = $state('');
  let showApiDialog = $state(false);
  let editingId = $state<number | null>(null);
  let editContent = $state('');
  let editTags = $state('');

  async function loadApiSettings() {
    try {
      const ep = await invoke<string | null>('get_setting', { key: 'note_api_endpoint' });
      const tk = await invoke<string | null>('get_setting', { key: 'note_api_token' });
      if (ep) apiEndpoint = ep;
      if (tk) apiToken = tk;
    } catch { /* ignore */ }
  }

  async function saveApiSettings() {
    try {
      await invoke('save_setting', { key: 'note_api_endpoint', value: apiEndpoint });
      await invoke('save_setting', { key: 'note_api_token', value: apiToken });
    } catch { /* ignore */ }
  }

  async function loadNotes() { try { noteList = await notes.list(50); } catch (e) { console.error(e); } }

  async function saveNote() {
    if (!content.trim()) return;
    try { await notes.save(content, tags || undefined); content = ''; tags = ''; toasts.show('闪念已保存', 'success'); await loadNotes(); }
    catch (e) { toasts.show(`保存失败: ${e}`, 'error'); }
  }

  async function searchNotes() {
    if (query.length >= 2) { try { noteList = await notes.search(query); } catch { noteList = []; } }
    else { await loadNotes(); }
  }

  async function deleteNote(id: number) {
    try { await notes.delete(id); noteList = noteList.filter((n) => n.id !== id); toasts.show('已删除', 'info'); }
    catch { toasts.show('删除失败', 'error'); }
  }

  async function exportNotes() {
    try { const path = await notes.exportMarkdown(); toasts.show(`已导出到: ${path}`, 'success'); await loadNotes(); }
    catch (e) { toasts.show(`导出失败: ${e}`, 'error'); }
  }

  async function sendToApi(id: number) {
    if (!apiEndpoint) { showApiDialog = true; return; }
    try { await notes.sendToApi(id, apiEndpoint, apiToken || undefined); toasts.show('已发送', 'success'); await loadNotes(); }
    catch (e) { toasts.show(`发送失败: ${e}`, 'error'); }
  }

  function startEdit(note: FlashNote) {
    editingId = note.id;
    editContent = note.content;
    editTags = note.tags || '';
  }

  function cancelEdit() {
    editingId = null;
  }

  async function saveEdit() {
    if (!editingId || !editContent.trim()) return;
    try {
      await notes.update(editingId, editContent, editTags || undefined);
      editingId = null;
      toasts.show('已更新', 'success');
      await loadNotes();
    } catch (e) {
      toasts.show(`更新失败: ${e}`, 'error');
    }
  }

  async function confirmApiDialog() {
    showApiDialog = false;
    await saveApiSettings();
  }

  onMount(() => { loadApiSettings(); loadNotes(); });
</script>

<div class="flex flex-col h-full panel-enter">
  <div class="p-3 border-b border-base-300/20">
    <textarea bind:value={content} placeholder="记录闪念..." rows="2"
      class="textarea textarea-bordered w-full resize-none text-sm"
      onkeydown={(e) => { if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); saveNote(); } }}></textarea>
    <div class="flex items-center gap-2 mt-2">
      <input type="text" bind:value={tags} placeholder="标签 (逗号分隔)" class="input input-sm input-bordered flex-1" />
      <button onclick={saveNote} class="btn btn-primary btn-sm" disabled={!content.trim()}>保存</button>
    </div>
  </div>

  <div class="px-3 py-2 border-b border-base-300/20 flex gap-2 items-center">
    <div class="search-glass flex items-center gap-2 px-3 py-1.5 flex-1">
      <SearchIcon size={13} color="oklch(0.5 0 0 / 0.4)" />
      <input type="text" bind:value={query} oninput={searchNotes} placeholder="搜索..." class="flex-1 bg-transparent outline-none text-sm" />
    </div>
    <button onclick={exportNotes} class="btn btn-xs btn-ghost gap-1" title="导出 Markdown">
      <ExportIcon size={13} /> 导出
    </button>
  </div>

  <div class="flex-1 overflow-y-auto">
    {#if noteList.length === 0}
      <div class="text-center py-10 opacity-60">
        <BulbIcon size={32} color="var(--color-note)" />
        <p class="text-sm mt-3">记录你的灵感闪念</p>
      </div>
    {:else}
      {#each noteList as note (note.id)}
        <div class="list-item group">
          <div class="flex items-start gap-2">
            <div class="flex-1 min-w-0">
              <p class="text-sm whitespace-pre-wrap">{truncate(note.content, 120)}</p>
              <div class="flex items-center gap-2 mt-1">
                <span class="text-xs opacity-40">{formatDate(note.created_at)}</span>
                {#if note.tags}{#each note.tags.split(',') as tag}<span class="badge badge-xs badge-outline">{tag.trim()}</span>{/each}{/if}
                {#if note.exported}<ExportIcon size={10} color="oklch(0.5 0 0 / 0.5)" />{/if}
              </div>
            </div>
            <div class="flex gap-0.5 opacity-0 group-hover:opacity-100 transition-opacity flex-shrink-0">
              <button class="btn btn-xs btn-ghost btn-circle" onclick={() => startEdit(note)} title="编辑">
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/><path d="m15 5 4 4"/></svg>
              </button>
              <button class="btn btn-xs btn-ghost btn-circle" onclick={() => sendToApi(note.id)} title="API"><ExportIcon size={12} /></button>
              <button class="btn btn-xs btn-ghost btn-circle hover:text-error" onclick={() => deleteNote(note.id)} title="删除"><TrashIcon size={12} /></button>
            </div>
          </div>
        </div>
        {/each}
    {/if}
  </div>

  {#if editingId !== null}
    <div class="modal-overlay fixed inset-2 bg-black/30 flex items-center justify-center z-50">
      <div class="modal-content bg-base-100 rounded-lg p-4 w-full h-full flex flex-col shadow-xl">
        <div class="flex items-center justify-between mb-3">
          <h3 class="font-bold">编辑闪念</h3>
          <button class="btn btn-xs btn-ghost btn-circle" onclick={cancelEdit} title="取消 (Esc)"><CloseIcon size={14} /></button>
        </div>
        <textarea bind:value={editContent} placeholder="编辑内容..."
          class="textarea textarea-bordered w-full flex-1 min-h-0 resize-y text-sm mb-2 leading-relaxed"
          onkeydown={(e) => { if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); saveEdit(); } if (e.key === 'Escape') cancelEdit(); }}></textarea>
        <input type="text" bind:value={editTags} placeholder="标签 (逗号分隔)" class="input input-sm input-bordered w-full mb-3" />
        <div class="flex justify-end gap-2">
          <button onclick={cancelEdit} class="btn btn-sm btn-ghost">取消</button>
          <button onclick={saveEdit} class="btn btn-sm btn-primary" disabled={!editContent.trim()}>保存</button>
        </div>
      </div>
    </div>
  {/if}

  {#if showApiDialog}
    <div class="modal-overlay absolute inset-0 bg-black/20 flex items-center justify-center z-10">
      <div class="modal-content bg-base-100 rounded-lg p-4 w-80 shadow-xl">
        <h3 class="font-bold mb-3">API 端点</h3>
        <input type="text" bind:value={apiEndpoint} placeholder="https://api.example.com/notes" class="input input-sm input-bordered w-full mb-2" />
        <input type="text" bind:value={apiToken} placeholder="Token (可选)" class="input input-sm input-bordered w-full mb-3" />
        <div class="flex justify-end gap-2">
          <button onclick={() => (showApiDialog = false)} class="btn btn-sm btn-ghost">取消</button>
          <button onclick={confirmApiDialog} class="btn btn-sm btn-primary">确定</button>
        </div>
      </div>
    </div>
  {/if}

  <div class="px-3 py-2 border-t border-base-300/20 text-center">
    <span class="text-xs opacity-40">{noteList.length} 条闪念 · Ctrl+Enter 保存</span>
  </div>
</div>
