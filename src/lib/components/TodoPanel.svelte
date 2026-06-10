<script lang="ts">
  import { onMount } from 'svelte';
  import { todos, type TodoItem } from '$lib/utils/tauri';
  import { truncate, formatDate } from '$lib/utils/fuzzy';
  import { toasts } from '$lib/stores/index';
  import TodoIcon from '$lib/icons/TodoIcon.svelte';
  import SearchIcon from '$lib/icons/SearchIcon.svelte';
  import TrashIcon from '$lib/icons/TrashIcon.svelte';
  import CloseIcon from '$lib/icons/CloseIcon.svelte';
  import CheckSquareIcon from '$lib/icons/CheckSquareIcon.svelte';

  type FilterType = 'all' | 'active' | 'completed';

  let todoList = $state<TodoItem[]>([]);
  let title = $state('');
  let description = $state('');
  let priority = $state<'low' | 'medium' | 'high'>('medium');
  let dueDate = $state('');
  let filter = $state<FilterType>('all');
  let query = $state('');
  let editingId = $state<number | null>(null);
  let editTitle = $state('');
  let editDescription = $state('');
  let editPriority = $state<'low' | 'medium' | 'high'>('medium');
  let editDueDate = $state('');
  let showAddForm = $state(false);
  let titleInput: HTMLInputElement | undefined = $state();

  const priorityConfig = {
    low: { label: '低', color: 'oklch(0.7 0.15 180)', badge: 'badge-info' },
    medium: { label: '中', color: 'oklch(0.75 0.15 85)', badge: 'badge-warning' },
    high: { label: '高', color: 'oklch(0.65 0.2 25)', badge: 'badge-error' },
  };

  let filteredList = $derived.by(() => {
    let list = todoList;
    if (query.length >= 1) {
      const q = query.toLowerCase();
      list = list.filter(
        (t) =>
          t.title.toLowerCase().includes(q) ||
          (t.description && t.description.toLowerCase().includes(q))
      );
    }
    return list;
  });

  let stats = $derived.by(() => {
    const total = todoList.length;
    const completed = todoList.filter((t) => t.completed).length;
    const active = total - completed;
    return { total, completed, active };
  });

  async function loadTodos() {
    try {
      todoList = await todos.list(filter === 'all' ? undefined : filter);
    } catch (e) {
      console.error(e);
    }
  }

  async function addTodo() {
    if (!title.trim()) return;
    try {
      await todos.create(
        title.trim(),
        description.trim() || undefined,
        priority,
        dueDate || undefined
      );
      title = '';
      description = '';
      priority = 'medium';
      dueDate = '';
      showAddForm = false;
      toasts.show('待办已添加', 'success');
      await loadTodos();
    } catch (e) {
      toasts.show(`添加失败: ${e}`, 'error');
    }
  }

  async function toggleTodo(id: number) {
    try {
      await todos.toggle(id);
      await loadTodos();
    } catch (e) {
      toasts.show(`操作失败: ${e}`, 'error');
    }
  }

  async function deleteTodo(id: number) {
    try {
      await todos.delete(id);
      todoList = todoList.filter((t) => t.id !== id);
      toasts.show('已删除', 'info');
    } catch (e) {
      toasts.show(`删除失败: ${e}`, 'error');
    }
  }

  function startEdit(todo: TodoItem) {
    editingId = todo.id;
    editTitle = todo.title;
    editDescription = todo.description || '';
    editPriority = todo.priority;
    editDueDate = todo.due_date || '';
  }

  async function saveEdit() {
    if (!editingId || !editTitle.trim()) return;
    try {
      await todos.update(
        editingId,
        editTitle.trim(),
        editDescription.trim() || undefined,
        editPriority,
        editDueDate || undefined
      );
      editingId = null;
      toasts.show('已更新', 'success');
      await loadTodos();
    } catch (e) {
      toasts.show(`更新失败: ${e}`, 'error');
    }
  }

  function cancelEdit() {
    editingId = null;
  }

  async function setFilter(f: FilterType) {
    filter = f;
    await loadTodos();
  }

  function isOverdue(todo: TodoItem): boolean {
    if (!todo.due_date || todo.completed) return false;
    return new Date(todo.due_date.replace(' ', 'T')) < new Date();
  }

  function formatDueDate(dateStr: string): string {
    try {
      const date = new Date(dateStr.replace(' ', 'T'));
      const now = new Date();
      const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
      const target = new Date(date.getFullYear(), date.getMonth(), date.getDate());
      const diffDays = Math.floor((target.getTime() - today.getTime()) / 86400000);
      if (diffDays === 0) return '今天';
      if (diffDays === 1) return '明天';
      if (diffDays === -1) return '昨天';
      if (diffDays < -1) return `${Math.abs(diffDays)}天前`;
      if (diffDays <= 7) return `${diffDays}天后`;
      return date.toLocaleDateString('zh-CN', { month: '2-digit', day: '2-digit' });
    } catch {
      return dateStr;
    }
  }

  onMount(() => {
    loadTodos();
  });
</script>

<div class="flex flex-col h-full panel-enter">
  <!-- Header with filter tabs -->
  <div class="p-3 border-b border-base-300/20">
    <div class="flex items-center justify-between mb-2">
      <div class="flex items-center gap-1.5">
        {#each [{ f: 'all' as FilterType, l: '全部' }, { f: 'active' as FilterType, l: '待办' }, { f: 'completed' as FilterType, l: '已完成' }] as tab}
          <button
            class="btn btn-xs {filter === tab.f ? 'btn-primary' : 'btn-ghost'}"
            onclick={() => setFilter(tab.f)}
          >
            {tab.l}
            {#if tab.f === 'all'}
              <span class="badge badge-xs">{stats.total}</span>
            {:else if tab.f === 'active'}
              <span class="badge badge-xs">{stats.active}</span>
            {:else}
              <span class="badge badge-xs">{stats.completed}</span>
            {/if}
          </button>
        {/each}
      </div>
      <button
        class="btn btn-primary btn-sm btn-circle"
        onclick={() => { showAddForm = !showAddForm; if (showAddForm) setTimeout(() => titleInput?.focus(), 50); }}
        title="添加待办"
      >
        +
      </button>
    </div>

    <!-- Search bar -->
    <div class="search-glass flex items-center gap-2 px-3 py-1.5">
      <SearchIcon size={13} color="oklch(0.5 0 0 / 0.4)" />
      <input
        type="text"
        bind:value={query}
        placeholder="搜索待办..."
        class="flex-1 bg-transparent outline-none text-sm"
      />
    </div>
  </div>

  <!-- Add form (collapsible) -->
  {#if showAddForm}
    <div class="expand-enter px-3 py-3 border-b border-base-300/20 bg-base-200/30">
      <input
        type="text"
        bind:this={titleInput}
        bind:value={title}
        placeholder="待办标题..."
        class="input input-sm input-bordered w-full mb-2"
        onkeydown={(e) => { if (e.key === 'Enter' && title.trim()) addTodo(); }}
      />
      <textarea
        bind:value={description}
        placeholder="描述 (可选)..."
        rows="1"
        class="textarea textarea-bordered textarea-sm w-full resize-none mb-2"
      ></textarea>
      <div class="flex items-center gap-2">
        <select bind:value={priority} class="select select-sm select-bordered flex-shrink-0">
          <option value="low">低优先级</option>
          <option value="medium">中优先级</option>
          <option value="high">高优先级</option>
        </select>
        <input
          type="date"
          bind:value={dueDate}
          class="input input-sm input-bordered flex-1"
        />
        <button onclick={addTodo} class="btn btn-primary btn-sm" disabled={!title.trim()}>
          添加
        </button>
      </div>
    </div>
  {/if}

  <!-- Todo list -->
  <div class="flex-1 overflow-y-auto">
    {#if filteredList.length === 0}
      <div class="text-center py-10 opacity-60">
        <TodoIcon size={32} color="var(--color-todo)" />
        <p class="text-sm mt-3">
          {#if query}
            没有匹配的待办
          {:else if filter === 'completed'}
            还没有已完成的待办
          {:else if filter === 'active'}
            所有待办都已完成 🎉
          {:else}
            点击 + 添加你的第一个待办
          {/if}
        </p>
      </div>
    {:else}
      {#each filteredList as todo, i (todo.id)}
        <!-- Editing mode -->
        {#if editingId === todo.id}
          <div class="px-4 py-3 border-b border-base-300/20 bg-primary/5">
            <input
              type="text"
              bind:value={editTitle}
              class="input input-sm input-bordered w-full mb-2"
              onkeydown={(e) => { if (e.key === 'Enter') saveEdit(); if (e.key === 'Escape') cancelEdit(); }}
            />
            <textarea
              bind:value={editDescription}
              placeholder="描述 (可选)..."
              rows="1"
              class="textarea textarea-bordered textarea-sm w-full resize-none mb-2"
            ></textarea>
            <div class="flex items-center gap-2">
              <select bind:value={editPriority} class="select select-sm select-bordered flex-shrink-0">
                <option value="low">低优先级</option>
                <option value="medium">中优先级</option>
                <option value="high">高优先级</option>
              </select>
              <input
                type="date"
                bind:value={editDueDate}
                class="input input-sm input-bordered flex-1"
              />
              <button onclick={saveEdit} class="btn btn-primary btn-sm">保存</button>
              <button onclick={cancelEdit} class="btn btn-ghost btn-sm">取消</button>
            </div>
          </div>
        {:else}
          <div
            class="list-item group {todo.completed ? 'opacity-60' : ''}"
            style="animation-delay: {Math.min(i * 0.02, 0.2)}s;"
          >
            <div class="flex items-start gap-3">
              <!-- Checkbox -->
              <button
                class="mt-0.5 flex-shrink-0 w-5 h-5 rounded-md border-2 flex items-center justify-center transition-all {todo.completed
                  ? 'border-primary bg-primary'
                  : 'border-base-300 hover:border-primary'}"
                onclick={() => toggleTodo(todo.id)}
                title={todo.completed ? '标记为未完成' : '标记为已完成'}
              >
                {#if todo.completed}
                  <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">
                    <polyline points="20 6 9 17 4 12" />
                  </svg>
                {/if}
              </button>

              <!-- Content -->
              <div class="flex-1 min-w-0">
                <div class="flex items-center gap-2">
                  <p class="text-sm font-medium {todo.completed ? 'line-through' : ''}">
                    {todo.title}
                  </p>
                  <!-- Priority dot -->
                  <span
                    class="w-2 h-2 rounded-full flex-shrink-0"
                    style="background: {priorityConfig[todo.priority].color};"
                    title="{priorityConfig[todo.priority].label}优先级"
                  ></span>
                </div>
                {#if todo.description}
                  <p class="text-xs opacity-50 mt-0.5 whitespace-pre-wrap">
                    {truncate(todo.description, 80)}
                  </p>
                {/if}
                <div class="flex items-center gap-2 mt-1">
                  {#if todo.due_date}
                    <span class="text-xs {isOverdue(todo) ? 'text-error font-medium' : 'opacity-40'}">
                      {#if isOverdue(todo)}⚠{/if}
                      {formatDueDate(todo.due_date)}
                    </span>
                  {/if}
                  <span class="text-xs opacity-30">{formatDate(todo.created_at)}</span>
                </div>
              </div>

              <!-- Actions -->
              <div class="flex gap-0.5 opacity-0 group-hover:opacity-100 transition-opacity flex-shrink-0">
                <button
                  class="btn btn-xs btn-ghost btn-circle"
                  onclick={() => startEdit(todo)}
                  title="编辑"
                >
                  <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z" />
                    <path d="m15 5 4 4" />
                  </svg>
                </button>
                <button
                  class="btn btn-xs btn-ghost btn-circle hover:text-error"
                  onclick={() => deleteTodo(todo.id)}
                  title="删除"
                >
                  <TrashIcon size={14} />
                </button>
              </div>
            </div>
          </div>
        {/if}
      {/each}
    {/if}
  </div>

  <!-- Footer stats -->
  <div class="px-3 py-2 border-t border-base-300/20 text-center">
    <span class="text-xs opacity-40">
      {stats.active} 项待办 · {stats.completed} 项已完成
      {#if stats.total > 0}
        · {Math.round((stats.completed / stats.total) * 100)}%
      {/if}
    </span>
  </div>
</div>
