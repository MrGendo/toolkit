<script lang="ts">
  import { onMount } from 'svelte';
  import { listen, type UnlistenFn } from '@tauri-apps/api/event';
  import { timer, formatTime, type TimerInfo } from '$lib/utils/tauri';
  import { timerRemaining, timerTotal, timerDisplay } from '$lib/stores/index';
  import { toasts } from '$lib/stores/index';
  import TimerIcon from '$lib/icons/TimerIcon.svelte';
  import SettingsIcon from '$lib/icons/SettingsIcon.svelte';

  let state = $state<TimerInfo | null>(null);
  let stats = $state({ sessions: 0, total_minutes: 0 });
  let settings = $state({ focus_minutes: 25, short_break_minutes: 5, long_break_minutes: 15, long_break_interval: 4 });
  let showSettings = $state(false);
  let unsubs: UnlistenFn[] = [];

  let progress = $derived(
    state && state.duration_secs > 0 ? ((state.duration_secs - state.remaining_secs) / state.duration_secs) * 100 : 0
  );
  let modeLabel = $derived(
    state ? (state.mode === 'focus' ? '专注' : state.mode === 'short_break' ? '短休息' : '长休息') : '番茄钟'
  );
  let modeColor = $derived(
    state ? (state.mode === 'focus' ? '#ef4444' : state.mode === 'short_break' ? '#10b981' : '#3b82f6') : '#ef4444'
  );

  async function loadState() {
    try { state = await timer.getState(); stats = await timer.getStats(); settings = await timer.getSettings() as typeof settings;
      timerRemaining.set(state.remaining_secs); timerTotal.set(state.duration_secs); } catch (e) { console.error(e); }
  }

  async function startFocus() { try { await timer.start('focus', settings.focus_minutes); await loadState(); toasts.show('专注模式开始', 'info'); } catch (e) { toasts.show(`启动失败: ${e}`, 'error'); } }
  async function startShortBreak() { try { await timer.start('short_break', settings.short_break_minutes); await loadState(); toasts.show('短休息开始', 'info'); } catch (e) { toasts.show(`启动失败: ${e}`, 'error'); } }
  async function startLongBreak() { try { await timer.start('long_break', settings.long_break_minutes); await loadState(); toasts.show('长休息开始', 'info'); } catch (e) { toasts.show(`启动失败: ${e}`, 'error'); } }
  async function stopTimer() { try { await timer.stop(); await loadState(); } catch (e) { toasts.show(`停止失败: ${e}`, 'error'); } }
  async function resetTimer() { try { await timer.reset(); await loadState(); } catch (e) { toasts.show(`重置失败: ${e}`, 'error'); } }

  async function saveSettings() {
    try { await timer.updateSettings(settings.focus_minutes, settings.short_break_minutes, settings.long_break_minutes, settings.long_break_interval);
      showSettings = false; toasts.show('设置已保存', 'success'); } catch (e) { toasts.show(`保存失败: ${e}`, 'error'); }
  }

  onMount(async () => {
    await loadState();
    const unsub1 = await listen('timer-tick', (event) => {
      const payload = event.payload as { remaining: number; total: number };
      timerRemaining.set(payload.remaining); timerTotal.set(payload.total);
      if (state) state.remaining_secs = payload.remaining;
    });
    const unsub2 = await listen('timer-completed', (event) => {
      const payload = event.payload as { mode: string; sessions: number };
      toasts.show(`${payload.mode === 'focus' ? '专注' : '休息'}结束! 已完成 ${payload.sessions} 个番茄`, 'success');
      loadState();
    });
    unsubs.push(unsub1, unsub2);
  });
  $effect(() => { return () => { unsubs.forEach((u) => u()); }; });
</script>

<div class="flex flex-col h-full panel-enter">
  <div class="flex-1 flex flex-col items-center justify-center p-6">
    <div class="relative w-44 h-44 mb-6">
      <svg class="w-full h-full transform -rotate-90" viewBox="0 0 100 100">
        <circle cx="50" cy="50" r="44" fill="none" stroke="currentColor" stroke-width="3" class="opacity-10" />
        <circle cx="50" cy="50" r="44" fill="none" stroke={modeColor} stroke-width="3.5"
          stroke-linecap="round" stroke-dasharray={2 * Math.PI * 44}
          stroke-dashoffset={2 * Math.PI * 44 * (1 - progress / 100)}
          style="transition: stroke-dashoffset 1s linear;" />
      </svg>
      <div class="absolute inset-0 flex flex-col items-center justify-center">
        <TimerIcon size={16} color={modeColor} />
        <span class="text-3xl font-mono font-bold mt-1" style="color: {modeColor};">
          {formatTime(state?.remaining_secs ?? 0)}
        </span>
        <span class="text-xs opacity-40 mt-0.5">{modeLabel} · {state?.is_running ? '运行中' : '已停止'}</span>
      </div>
    </div>

    <div class="flex gap-2 mb-3">
      <button onclick={startFocus} class="btn btn-sm {state?.is_running && state?.mode === 'focus' ? 'btn-error text-white' : 'btn-outline btn-error'}">
        专注 ({settings.focus_minutes}min)
      </button>
      <button onclick={startShortBreak} class="btn btn-sm {state?.is_running && state?.mode === 'short_break' ? 'btn-success text-white' : 'btn-outline btn-success'}">
        短休息
      </button>
      <button onclick={startLongBreak} class="btn btn-sm {state?.is_running && state?.mode === 'long_break' ? 'btn-info text-white' : 'btn-outline btn-info'}">
        长休息
      </button>
    </div>

    <div class="flex gap-2">
      {#if state?.is_running}<button onclick={stopTimer} class="btn btn-sm btn-ghost">暂停</button>{/if}
      <button onclick={resetTimer} class="btn btn-sm btn-ghost">重置</button>
      <button onclick={() => (showSettings = !showSettings)} class="btn btn-sm btn-ghost gap-1">
        <SettingsIcon size={14} /> 设置
      </button>
    </div>
  </div>

  {#if showSettings}
    <div class="p-4 border-t border-base-300/20 bg-base-200/30">
      <div class="grid grid-cols-2 gap-3">
        <label class="form-control w-full">
          <div class="label py-1"><span class="label-text text-xs">专注 (分钟)</span></div>
          <input type="number" bind:value={settings.focus_minutes} min="1" max="120" class="input input-xs input-bordered w-full" />
        </label>
        <label class="form-control w-full">
          <div class="label py-1"><span class="label-text text-xs">短休息 (分钟)</span></div>
          <input type="number" bind:value={settings.short_break_minutes} min="1" max="30" class="input input-xs input-bordered w-full" />
        </label>
        <label class="form-control w-full">
          <div class="label py-1"><span class="label-text text-xs">长休息 (分钟)</span></div>
          <input type="number" bind:value={settings.long_break_minutes} min="1" max="60" class="input input-xs input-bordered w-full" />
        </label>
        <label class="form-control w-full">
          <div class="label py-1"><span class="label-text text-xs">长休息间隔 (次)</span></div>
          <input type="number" bind:value={settings.long_break_interval} min="2" max="10" class="input input-xs input-bordered w-full" />
        </label>
      </div>
      <div class="flex justify-end mt-3"><button onclick={saveSettings} class="btn btn-primary btn-sm">保存</button></div>
    </div>
  {/if}

  <div class="p-3 border-t border-base-300/20">
    <div class="flex items-center justify-around text-center">
      <div><p class="text-2xl font-bold">{stats.sessions}</p><p class="text-xs opacity-40">今日番茄</p></div>
      <div class="divider divider-horizontal"></div>
      <div><p class="text-2xl font-bold">{stats.total_minutes}</p><p class="text-xs opacity-40">专注分钟</p></div>
    </div>
  </div>
</div>
