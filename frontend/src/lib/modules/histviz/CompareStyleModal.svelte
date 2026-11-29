<script>
  // Style of one compared series: its color, width and line style. The source series keeps
  // the chart's own style; only the comparison line is edited here. Edits apply live
  // (`onpatch`), so the chart behind the modal is the preview.
  import Modal from '$lib/ui/Modal.svelte';
  import { t } from '$lib/i18n';
  import { LINE_STYLES } from './settings.js';

  let { open = $bindable(false), series = null, color = '', onpatch, onclose } = $props();
</script>

<Modal bind:open title={series?.ticker ?? ''} size="sm" {onclose}>
  {#if series}
    <div class="style-grid">
      <label class="field">
        <span>{$t('histviz.modal.line')}</span>
        <input
          type="color"
          value={series.color || color || '#c9a45c'}
          oninput={(e) => onpatch?.({ color: e.currentTarget.value })}
        />
      </label>
      <label class="field">
        <span>{$t('histviz.modal.width')}</span>
        <input
          type="number"
          min="0.5"
          max="8"
          step="0.5"
          placeholder={$t('histviz.modal.auto')}
          value={series.width ?? ''}
          oninput={(e) => {
            const w = Number(e.currentTarget.value);
            onpatch?.({ width: w > 0 ? Math.min(8, w) : null });
          }}
        />
      </label>
      <div class="field">
        <span>{$t('histviz.modal.lineType')}</span>
        <div class="seg">
          {#each LINE_STYLES as ls (ls)}
            <button
              type="button"
              class:on={(series.lineType || 'solid') === ls}
              onclick={() => onpatch?.({ lineType: ls })}
            >
              {$t(`histviz.settings.line${ls[0].toUpperCase()}${ls.slice(1)}`)}
            </button>
          {/each}
        </div>
      </div>
    </div>
  {/if}
</Modal>

<style>
  .style-grid {
    display: flex;
    align-items: flex-start;
    flex-wrap: wrap;
  }
  .field {
    display: flex;
    flex-direction: column;
  }
  input[type='color'] {
    height: var(--style-h);
    box-sizing: border-box;
  }
  input[type='number'] {
    height: var(--style-h);
    box-sizing: border-box;
  }
  .seg {
    display: flex;
    height: var(--style-h);
  }
  .seg button {
    box-sizing: border-box;
    padding: 0 var(--space-3);
  }
  .seg button + button {
    border-left: none;
  }
  .seg button.on {
    border-color: var(--border-control);
  }
  /* ───────── Design V2 (MODALS.md §4): sunken fields, segmented line type ───────── */
  :global(:root) .style-grid {
    gap: var(--space-4) var(--space-3);
    --style-h: 40px;
  }
  :global(:root) .field {
    gap: 6px;
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  :global(:root) input[type='color'] {
    width: 52px;
    padding: 4px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--field-bg);
    cursor: pointer;
  }
  :global(:root) input[type='number'] {
    width: 80px;
    font-family: var(--font-mono);
  }
  :global(:root) .seg {
    gap: 2px;
    padding: 2px;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }
  :global(:root) .seg button {
    height: 36px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--text-secondary);
    font-size: 12.5px;
  }
  :global(:root) .seg button.on {
    background: var(--bg-surface);
    color: var(--text-primary);
    font-weight: var(--weight-semibold);
    box-shadow: var(--ring-surface);
  }
</style>
