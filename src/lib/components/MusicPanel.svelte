<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import { music, type Song, type PlayerState } from '$lib/utils/tauri';
  import { toasts } from '$lib/stores/index';
  import MusicIcon from '$lib/icons/MusicIcon.svelte';
  import FolderIcon from '$lib/icons/FolderIcon.svelte';
  import PlayIcon from '$lib/icons/PlayIcon.svelte';
  import PauseIcon from '$lib/icons/PauseIcon.svelte';
  import SkipForwardIcon from '$lib/icons/SkipForwardIcon.svelte';
  import SkipBackIcon from '$lib/icons/SkipBackIcon.svelte';

  type Repeat = 'off' | 'all' | 'one';

  let folder = $state<string | null>(null);
  let songs = $state<Song[]>([]);
  let currentIdx = $state(-1);
  let query = $state('');
  let volume = $state(0.7);
  let shuffle = $state(false);
  let repeat = $state<Repeat>('off');
  let playerState = $state<PlayerState>({ position_secs: 0, duration_secs: 0, is_paused: false, is_empty: true });
  let scanning = $state(false);
  let pollTimer: ReturnType<typeof setInterval> | null = null;
  // 标记"用户主动停止"，避免被误判为"播完自动下一首"
  let userStopped = false;

  let filtered = $derived(
    query.trim()
      ? songs.filter((s) => s.title.toLowerCase().includes(query.trim().toLowerCase()))
      : songs
  );

  let currentSong = $derived(currentIdx >= 0 && currentIdx < songs.length ? songs[currentIdx] : null);
  let isPlaying = $derived(!playerState.is_empty && !playerState.is_paused);

  function fmt(secs: number | null | undefined): string {
    if (secs == null || !isFinite(secs) || secs <= 0) return '--:--';
    const m = Math.floor(secs / 60);
    const s = Math.floor(secs % 60);
    return `${m}:${s.toString().padStart(2, '0')}`;
  }

  function shortName(path: string): string {
    // 文件夹短显示：取最后一段
    const parts = path.replace(/\\/g, '/').split('/').filter(Boolean);
    return parts[parts.length - 2] || path;
  }

  async function pickFolder() {
    const selected = await open({ directory: true, multiple: false, title: '选择音乐文件夹' });
    if (typeof selected !== 'string' || !selected) return;
    await setFolder(selected);
  }

  async function setFolder(dir: string) {
    folder = dir;
    try {
      await invoke('save_setting', { key: 'music_folder', value: dir });
    } catch { /* ignore */ }
    await scan(dir);
  }

  async function scan(dir: string) {
    scanning = true;
    try {
      songs = await music.scan(dir);
      currentIdx = -1;
      if (songs.length === 0) toasts.show('该文件夹没有可播放的音频', 'info');
    } catch (e) {
      toasts.show(`扫描失败: ${e}`, 'error');
    }
    scanning = false;
  }

  async function playSong(idx: number) {
    if (idx < 0 || idx >= songs.length) return;
    currentIdx = idx;
    userStopped = false;
    try {
      await music.play(songs[idx].path);
    } catch (e) {
      toasts.show(`播放失败: ${e}`, 'error');
    }
  }

  async function togglePlayPause() {
    if (currentIdx < 0 && songs.length > 0) {
      await playSong(0);
      return;
    }
    if (currentIdx < 0) return;
    try {
      if (playerState.is_paused) await music.resume();
      else if (playerState.is_empty) await playSong(currentIdx);
      else await music.pause();
    } catch { /* ignore */ }
  }

  function nextIndex(): number {
    if (songs.length === 0) return -1;
    if (shuffle) {
      if (songs.length === 1) return currentIdx;
      let r = currentIdx;
      while (r === currentIdx) r = Math.floor(Math.random() * songs.length);
      return r;
    }
    const n = currentIdx + 1;
    if (n >= songs.length) return repeat === 'all' ? 0 : -1;
    return n;
  }

  function prevIndex(): number {
    if (songs.length === 0) return -1;
    // 播放超过 3 秒就回到本曲开头，否则上一首
    if (playerState.position_secs > 3) return currentIdx;
    const p = currentIdx - 1;
    if (p < 0) return repeat === 'all' ? songs.length - 1 : 0;
    return p;
  }

  async function goNext() {
    const n = nextIndex();
    if (n >= 0) await playSong(n);
    else { await music.stop(); userStopped = true; currentIdx = -1; }
  }

  async function goPrev() {
    const p = prevIndex();
    if (p >= 0) await playSong(p);
  }

  async function stopPlayback() {
    userStopped = true;
    await music.stop();
  }

  async function onVolume(e: Event) {
    const v = parseFloat((e.target as HTMLInputElement).value);
    volume = v;
    await music.setVolume(v);
    try { await invoke('save_setting', { key: 'music_volume', value: String(v) }); } catch { /* ignore */ }
  }

  async function onSeek(e: MouseEvent, total: number) {
    if (total <= 0 || !e.currentTarget) return;
    const el = e.currentTarget as HTMLElement;
    const rect = el.getBoundingClientRect();
    const ratio = Math.min(1, Math.max(0, (e.clientX - rect.left) / rect.width));
    await music.seek(ratio * total);
  }

  function toggleShuffle() {
    shuffle = !shuffle;
    try { invoke('save_setting', { key: 'music_shuffle', value: shuffle ? 'true' : 'false' }); } catch { /* ignore */ }
  }

  function cycleRepeat() {
    repeat = repeat === 'off' ? 'all' : repeat === 'all' ? 'one' : 'off';
    try { invoke('save_setting', { key: 'music_repeat', value: repeat }); } catch { /* ignore */ }
  }

  // 轮询播放状态 + 自动下一首检测
  async function pollState() {
    try {
      const st = await music.getState();
      const wasPlaying = !playerState.is_empty && !playerState.is_paused;
      playerState = st;
      // 自动下一首：刚才是"在播"，现在变成"空了"，且不是用户主动停的
      if (wasPlaying && st.is_empty && !userStopped && currentIdx >= 0) {
        if (repeat === 'one') {
          await playSong(currentIdx);
        } else {
          await goNext();
        }
      }
      if (!st.is_empty) userStopped = false;
    } catch { /* ignore */ }
  }

  onMount(async () => {
    // 读设置
    try {
      const [f, v, sh, rp] = await Promise.all([
        invoke<string | null>('get_setting', { key: 'music_folder' }),
        invoke<string | null>('get_setting', { key: 'music_volume' }),
        invoke<string | null>('get_setting', { key: 'music_shuffle' }),
        invoke<string | null>('get_setting', { key: 'music_repeat' }),
      ]);
      if (f) { folder = f; await scan(f); }
      if (v) { volume = parseFloat(v); await music.setVolume(volume); }
      if (sh === 'true') shuffle = true;
      if (rp === 'all' || rp === 'one') repeat = rp;
    } catch { /* ignore */ }
    pollTimer = setInterval(pollState, 500);
  });

  $effect(() => {
    return () => { if (pollTimer) clearInterval(pollTimer); };
  });

  let progressPct = $derived(
    playerState.duration_secs > 0
      ? Math.min(100, (playerState.position_secs / playerState.duration_secs) * 100)
      : 0
  );
</script>

<div class="flex flex-col h-full panel-enter">
  {#if !folder}
    <!-- 空状态：选择文件夹 -->
    <div class="flex-1 flex flex-col items-center justify-center opacity-70">
      <MusicIcon size={40} color="var(--color-snippet)" />
      <p class="text-sm mt-4">还没有选择音乐文件夹</p>
      <button onclick={pickFolder} class="btn btn-primary btn-sm mt-4 gap-1">
        <FolderIcon size={14} color="white" /> 选择文件夹
      </button>
    </div>
  {:else}
    <!-- 顶部：文件夹信息 -->
    <div class="px-3 py-2 border-b border-base-300/20 flex items-center gap-2">
      <FolderIcon size={14} color="var(--color-snippet)" />
      <span class="text-xs opacity-60 truncate flex-1" title={folder}>{shortName(folder)} · {songs.length} 首</span>
      <button onclick={pickFolder} class="btn btn-xs btn-ghost gap-1" title="更换文件夹">
        更换
      </button>
    </div>

    <!-- 搜索 -->
    <div class="px-3 py-2 border-b border-base-300/20">
      <div class="search-glass flex items-center gap-2 px-3 py-1.5">
        <input
          type="text"
          bind:value={query}
          placeholder="搜索歌曲..."
          class="flex-1 bg-transparent outline-none text-sm"
        />
      </div>
    </div>

    <!-- 播放列表 -->
    <div class="flex-1 overflow-y-auto">
      {#if scanning}
        <div class="flex justify-center py-8"><span class="loading loading-spinner loading-sm"></span></div>
      {:else if filtered.length === 0}
        <div class="text-center py-10 opacity-60">
          <MusicIcon size={28} color="var(--color-snippet)" />
          <p class="text-sm mt-3">{songs.length === 0 ? '该文件夹没有音频文件' : '未找到匹配歌曲'}</p>
        </div>
      {:else}
        {#each filtered as song, i (song.path)}
          {@const realIdx = songs.indexOf(song)}
          <div
            class="list-item flex items-center gap-3 group {realIdx === currentIdx ? 'active' : ''}"
            role="button" tabindex="0"
            onclick={() => playSong(realIdx)}
            onkeydown={(e) => e.key === 'Enter' && playSong(realIdx)}
          >
            <div class="flex-shrink-0 w-6 flex items-center justify-center">
              {#if realIdx === currentIdx && isPlaying}
                <PauseIcon size={13} color="white" />
              {:else if realIdx === currentIdx}
                <PlayIcon size={13} color="white" />
              {:else}
                <span class="text-xs opacity-30">{i + 1}</span>
              {/if}
            </div>
            <div class="flex-1 min-w-0">
              <p class="text-sm font-medium truncate">{song.title}</p>
            </div>
            <span class="text-xs opacity-40 flex-shrink-0">{fmt(song.duration_secs)}</span>
          </div>
        {/each}
      {/if}
    </div>

    <!-- 底部：当前播放 + 控件 -->
    <div class="border-t border-base-300/20 px-3 py-2 bg-base-200/30">
      <!-- 歌名 + 进度 -->
      <div class="flex items-center justify-between mb-1.5">
        <span class="text-xs font-medium truncate flex-1" style="color: var(--color-snippet);">
          {currentSong ? currentSong.title : '未在播放'}
        </span>
        <span class="text-[11px] opacity-50 flex-shrink-0 ml-2 tabular-nums">
          {fmt(playerState.position_secs)} / {fmt(playerState.duration_secs)}
        </span>
      </div>
      <!-- 进度条（可点击 seek） -->
      <div
        class="h-1.5 bg-base-300/50 rounded-full cursor-pointer relative mb-2"
        onclick={(e) => onSeek(e, playerState.duration_secs)}
        role="slider"
        tabindex="-1"
      >
        <div class="absolute inset-y-0 left-0 rounded-full transition-[width] duration-200"
             style="width: {progressPct}%; background: var(--color-snippet);"></div>
      </div>
      <!-- 控件 -->
      <div class="flex items-center gap-1">
        <button onclick={goPrev} class="btn btn-xs btn-ghost btn-circle" title="上一首" disabled={songs.length === 0}>
          <SkipBackIcon size={15} />
        </button>
        <button onclick={togglePlayPause} class="btn btn-sm btn-circle text-white"
                style="background: var(--color-snippet);"
                title={isPlaying ? '暂停' : '播放'}
                disabled={songs.length === 0}>
          {#if isPlaying}
            <PauseIcon size={16} color="white" />
          {:else}
            <PlayIcon size={16} color="white" />
          {/if}
        </button>
        <button onclick={goNext} class="btn btn-xs btn-ghost btn-circle" title="下一首" disabled={songs.length === 0}>
          <SkipForwardIcon size={15} />
        </button>

        <!-- shuffle + repeat -->
        <button onclick={toggleShuffle}
                class="btn btn-xs btn-circle ml-1 {shuffle ? '' : 'btn-ghost'}"
                style={shuffle ? 'background: var(--color-snippet); color: white;' : ''}
                title="随机播放">
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M16 3h5v5"/><path d="M4 20 21 3"/><path d="M21 16v5h-5"/><path d="m15 15 6 6"/><path d="M4 4l5 5"/>
          </svg>
        </button>
        <button onclick={cycleRepeat}
                class="btn btn-xs btn-circle {repeat !== 'off' ? '' : 'btn-ghost'}"
                style={repeat !== 'off' ? 'background: var(--color-snippet); color: white;' : ''}
                title="重复: {repeat === 'off' ? '关闭' : repeat === 'all' ? '列表循环' : '单曲循环'}">
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            {#if repeat === 'one'}
              <path d="m17 2 4 4-4 4"/><path d="M3 11v-1a4 4 0 0 1 4-4h14"/><path d="m7 22-4-4 4-4"/><path d="M21 13v1a4 4 0 0 1-4 4H3"/>
              <path d="M11 10h1v4" stroke-width="2.5"/>
            {:else}
              <path d="m17 2 4 4-4 4"/><path d="M3 11v-1a4 4 0 0 1 4-4h14"/><path d="m7 22-4-4 4-4"/><path d="M21 13v1a4 4 0 0 1-4 4H3"/>
            {/if}
          </svg>
        </button>

        <!-- 音量 -->
        <div class="flex items-center gap-1 ml-auto flex-1 max-w-[100px]">
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="opacity-50 flex-shrink-0">
            <polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/>
          </svg>
          <input type="range" min="0" max="1" step="0.01" value={volume}
                 oninput={onVolume}
                 class="range range-xs range-primary flex-1 h-1" />
        </div>
      </div>
    </div>
  {/if}
</div>
