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

<ul class="prose points" dir="auto">
  {#each paragraphs as runs, i (i)}
    <li>
      {#each runs as run, j (j)}
        {#if run.term}<span class="term"
            >{run.text}<span class="pop"
              ><span class="bubble" dir="auto"
                >{#if run.hint}<span class="hint">{run.hint}</span>{/if}{#if onask}<button
                    class="link mono ask"
                    onclick={() => onask(run.text)}
                    >{t(run.hint ? "term.more" : "term.ask", { term: run.text })}</button
                  >{/if}</span
              ></span
            ></span
          >{:else}{run.text}{/if}
      {/each}
    </li>
  {/each}
</ul>

<style>
  .points {
    list-style: circle;
    margin: 0;
    padding-inline-start: 1.2em;
  }
  .points li + li {
    margin-top: var(--space-2);
  }
  .points li::marker {
    color: var(--ink-3);
  }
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
  .term:hover .pop {
    display: block;
  }
  .bubble {
    display: flex;
    flex-direction: column;
    gap: 4px;
    width: max-content;
    max-width: 320px;
    font-size: var(--size-1);
    line-height: 1.4;
    color: var(--ink);
    background: var(--paper);
    border: var(--border);
    padding: 6px 10px;
  }
  .ask {
    font-size: var(--size-0);
    align-self: flex-start;
  }
</style>
