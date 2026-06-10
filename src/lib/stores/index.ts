import { writable, derived } from 'svelte/store';

// Active panel state
export type PanelType = 'clipboard' | 'todo' | 'note' | 'timer' | 'music';

function createPanelStore() {
  const { subscribe, set } = writable<PanelType>('clipboard');

  return {
    subscribe,
    switchTo: (panel: PanelType) => set(panel),
  };
}

export const activePanel = createPanelStore();

// Timer tick state (updated by events from backend)
export const timerRemaining = writable<number>(0);
export const timerTotal = writable<number>(0);

// Formatted timer display
export const timerDisplay = derived(
  [timerRemaining],
  ([$remaining]) => {
    const m = Math.floor($remaining / 60);
    const s = $remaining % 60;
    return `${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`;
  }
);

// Toast notifications
export interface Toast {
  id: number;
  message: string;
  type: 'success' | 'error' | 'info';
}

function createToastStore() {
  const { subscribe, update } = writable<Toast[]>([]);
  let nextId = 0;

  return {
    subscribe,
    show: (message: string, type: Toast['type'] = 'info') => {
      const id = nextId++;
      update((toasts) => [...toasts, { id, message, type }]);
      setTimeout(() => {
        update((toasts) => toasts.filter((t) => t.id !== id));
      }, 2500);
    },
  };
}

export const toasts = createToastStore();

// Window visibility
export const windowVisible = writable<boolean>(true);

// Theme management
export type ThemeMode = 'light' | 'dark' | 'system';

function createThemeStore() {
  const { subscribe, set } = writable<ThemeMode>('system');

  function applyTheme(mode: ThemeMode) {
    const resolved = mode === 'system'
      ? (window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light')
      : mode;
    document.documentElement.setAttribute('data-theme', resolved);
  }

  return {
    subscribe,
    init: (saved: ThemeMode) => {
      set(saved);
      applyTheme(saved);
    },
    toggle: () => {
      let current: ThemeMode = 'system';
      const unsub = subscribe((v) => (current = v));
      unsub();
      const next: ThemeMode = current === 'light' ? 'dark' : 'light';
      set(next);
      applyTheme(next);
    },
    set: (mode: ThemeMode) => {
      set(mode);
      applyTheme(mode);
    },
  };
}

export const themeMode = createThemeStore();
