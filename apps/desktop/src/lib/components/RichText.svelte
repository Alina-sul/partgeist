<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { parseRich } from "$lib/richtext";

  interface Props {
    text: string;
    /** When given, hovering a marked term offers to ask Claude about it. */
    onask?: (term: string) => void;
  }
  let { text, onask }: Props = $props();
  const paragraphs = $derived(parseRich(text));
</script>

<div class="prose" dir="auto">
  {#each paragraphs as runs, i (i)}
    <p>
      {#each runs as run, j (j)}
        {#if run.term}<span class="term"
            >{run.text}{#if onask}<span class="pop"
                ><button class="bubble mono" onclick={() => onask(run.text)}
                  >{t("term.ask", { term: run.text })}</button
                ></span
              >{/if}</span
          >{:else}{run.text}{/if}
      {/each}
    </p>
  {/each}
</div>

<style>
  .term {
    position: relative;
    color: var(--accent);
    border-bottom: 1px dashed var(--accent);
    cursor: help;
  }
  .pop {
    display: none;
    position: absolute;
    inset-inline-start: 0;
    bottom: 100%;
    padding-bottom: 4px;
    z-index: 2;
  }
  .term:hover .pop,
  .term:focus-within .pop {
    display: block;
  }
  .bubble {
    font-size: var(--size-0);
    white-space: nowrap;
    background: var(--paper);
    color: var(--ink);
    border: var(--border);
    padding: 3px 8px;
    cursor: pointer;
  }
  .bubble:hover {
    background: var(--accent);
    color: var(--accent-ink);
    border-color: var(--accent);
  }
</style>
