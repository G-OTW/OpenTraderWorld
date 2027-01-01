<script>
  // A secret field with an eye button (SETTINGS.md §2). The eye only flips the input between
  // masked and shown on this screen; nothing is stored or sent. Outside the Settings page the
  // eye is hidden and the input renders as a plain password field.
  import Icon from '$lib/ui/Icon.svelte';
  import { t } from '$lib/i18n';
  import '../settings-v2.css';

  let { value = $bindable(''), shown = $bindable(false), ...rest } = $props();
</script>

<span class="sx-secret">
  <input class="sx-secret-in" type={shown ? 'text' : 'password'} bind:value {...rest} />
  <button
    type="button"
    class="sx-ia sx-v2"
    aria-label={shown ? $t('settings.ui.hide') : $t('settings.ui.show')}
    aria-pressed={shown}
    onclick={() => (shown = !shown)}
  >
    <Icon name={shown ? 'eye-off' : 'eye'} size={14} />
  </button>
</span>
