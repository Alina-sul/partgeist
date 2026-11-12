<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  // Inline confirmation (browser dialogs are not allowed inside the webview).
  interface Props {
    message: string;
    confirmLabel?: string;
    onconfirm: () => void;
    oncancel: () => void;
  }
  let { message, confirmLabel, onconfirm, oncancel }: Props = $props();
</script>

<div class="confirm" role="alertdialog">
  <span class="mono">{message}</span>
  <button class="btn btn-danger" onclick={onconfirm}>{confirmLabel ?? t("common.delete")}</button>
  <button class="btn btn-quiet" onclick={oncancel}>{t("common.cancel")}</button>
</div>

<style>
  .confirm {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    border: 1px solid var(--accent);
    border-radius: var(--radius);
    padding: 6px;
    padding-inline-start: 12px;
  }
</style>
