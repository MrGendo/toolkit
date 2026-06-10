<script lang="ts">
  import { toasts } from '$lib/stores/index';
</script>

<div class="fixed bottom-4 right-4 z-50 flex flex-col gap-2">
  {#each $toasts as toast (toast.id)}
    <div
      class="alert alert-{toast.type} alert-sm shadow-lg toast-enter"
    >
      <span>{toast.message}</span>
    </div>
  {/each}
</div>

<style>
  .toast-enter {
    animation: toastIn 0.2s ease-out;
  }
  @keyframes toastIn {
    from {
      opacity: 0;
      transform: translateY(10px) scale(0.95);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }
</style>
