<script lang="ts">
  // Inline confirmation (browser dialogs are not allowed inside the webview).
  interface Props {
    message: string;
    confirmLabel?: string;
    onconfirm: () => void;
    oncancel: () => void;
  }
  let { message, confirmLabel = "Delete", onconfirm, oncancel }: Props = $props();
</script>

<div class="confirm" role="alertdialog">
  <span class="mono">{message}</span>
  <button class="btn btn-danger" onclick={onconfirm}>{confirmLabel}</button>
  <button class="btn btn-quiet" onclick={oncancel}>Cancel</button>
</div>

<style>
  .confirm {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    border: 1px solid var(--accent);
    border-radius: var(--radius);
    padding: 6px 6px 6px 12px;
  }
</style>
