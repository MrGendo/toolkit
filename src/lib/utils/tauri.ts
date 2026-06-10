import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';

// Re-export for convenience
export { invoke, listen, getCurrentWindow };

// Types
export interface ClipItem {
  id: number;
  content_type: string;
  text_content: string | null;
  image_path: string | null;
  created_at: string;
  pinned: boolean;
}

export interface FlashNote {
  id: number;
  content: string;
  tags: string | null;
  created_at: string;
  exported: boolean;
  api_sent: boolean;
}

export interface TodoItem {
  id: number;
  title: string;
  description: string | null;
  completed: boolean;
  priority: 'low' | 'medium' | 'high';
  due_date: string | null;
  sort_order: number;
  created_at: string;
  updated_at: string;
}

export interface TimerInfo {
  mode: string;
  duration_secs: number;
  remaining_secs: number;
  is_running: boolean;
  sessions_completed: number;
}

// Clipboard commands
export const clipboard = {
  list: (limit?: number) => invoke<ClipItem[]>('list_clipboard', { limit }),
  search: (query: string) => invoke<ClipItem[]>('search_clipboard', { query }),
  write: (id: number) => invoke<void>('write_clipboard', { id }),
  delete: (id: number) => invoke<void>('delete_clipboard', { id }),
  togglePin: (id: number) => invoke<boolean>('toggle_pin_clipboard', { id }),
  clear: () => invoke<void>('clear_clipboard'),
  readImage: (id: number) => invoke<string | null>('read_clipboard_image', { id }),
};

// Todo commands — keys must match Rust parameter names (snake_case)
export const todos = {
  create: (title: string, description?: string, priority?: string, due_date?: string) =>
    invoke<TodoItem>('create_todo', { title, description, priority, due_date }),
  list: (filter?: string) => invoke<TodoItem[]>('list_todos', { filter }),
  update: (id: number, title?: string, description?: string, priority?: string, due_date?: string) =>
    invoke<TodoItem>('update_todo', { id, title, description, priority, due_date }),
  delete: (id: number) => invoke<void>('delete_todo', { id }),
  toggle: (id: number) => invoke<TodoItem>('toggle_todo', { id }),
  reorder: (ordered_ids: number[]) => invoke<void>('reorder_todos', { ordered_ids }),
};

// Notes commands — keys must match Rust parameter names (snake_case)
export const notes = {
  save: (content: string, tags?: string) => invoke<number>('save_flash_note', { content, tags }),
  list: (limit?: number) => invoke<FlashNote[]>('list_flash_notes', { limit }),
  search: (query: string) => invoke<FlashNote[]>('search_flash_notes', { query }),
  delete: (id: number) => invoke<void>('delete_flash_note', { id }),
  exportMarkdown: (ids?: number[]) => invoke<string>('export_notes_markdown', { ids }),
  sendToApi: (note_id: number, endpoint: string, token?: string) =>
    invoke<void>('send_note_to_api', { note_id, endpoint, token }),
  update: (id: number, content: string, tags?: string) =>
    invoke<void>('update_flash_note', { id, content, tags }),
};

// Timer commands — keys must match Rust parameter names (snake_case)
export const timer = {
  start: (mode: string, minutes?: number) => invoke<void>('start_pomodoro', { mode, minutes }),
  stop: () => invoke<void>('stop_pomodoro'),
  reset: () => invoke<void>('reset_pomodoro'),
  getState: () => invoke<TimerInfo>('get_pomodoro_state'),
  getStats: () => invoke<{ sessions: number; total_minutes: number }>('get_pomodoro_stats'),
  getSettings: () => invoke<Record<string, number>>('get_pomodoro_settings'),
  updateSettings: (focus_minutes: number, short_break_minutes: number, long_break_minutes: number, long_break_interval: number) =>
    invoke<void>('update_pomodoro_settings', {
      focus_minutes,
      short_break_minutes,
      long_break_minutes,
      long_break_interval,
    }),
};

// Window helpers
export async function hideWindow() {
  const win = getCurrentWindow();
  await win.hide();
}

// Music types
export interface Song {
  path: string;
  title: string;
  duration_secs: number | null;
}

export interface PlayerState {
  position_secs: number;
  duration_secs: number;
  is_paused: boolean;
  is_empty: boolean;
}

// Music commands
export const music = {
  scan: (folder: string) => invoke<Song[]>('scan_music', { folder }),
  play: (path: string) => invoke<void>('music_play', { path }),
  pause: () => invoke<void>('music_pause'),
  resume: () => invoke<void>('music_resume'),
  stop: () => invoke<void>('music_stop'),
  setVolume: (volume: number) => invoke<void>('music_set_volume', { volume }),
  seek: (secs: number) => invoke<void>('music_seek', { secs }),
  getState: () => invoke<PlayerState>('music_get_state'),
};

export function formatTime(seconds: number): string {
  const m = Math.floor(seconds / 60);
  const s = seconds % 60;
  return `${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`;
}
