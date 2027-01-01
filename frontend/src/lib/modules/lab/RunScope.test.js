// The run scope form shows the study's stored scope and settles (its sync effect must not
// depend on the draft it writes, which looped and crashed the study's Universe tab).
import { expect, it, vi } from 'vitest';
import { fireEvent, render } from '@testing-library/svelte';
import RunScope from './RunScope.svelte';
import { labApi } from './api.js';

it('mounts on a study and follows its stored scope', async () => {
  const study = { id: 's1', run_scope: { from: '2026-01-05T00:00:00Z', until: '' } };
  const { container, rerender } = render(RunScope, { study });
  const from = () => container.querySelector('input[type="date"]').value;
  expect(from()).toBe('2026-01-05');
  await rerender({ study: { ...study, run_scope: { from: '2026-02-01T00:00:00Z' } } });
  expect(from()).toBe('2026-02-01');
});

it('saves an untouched form as an empty scope', async () => {
  const save = vi.spyOn(labApi, 'saveStudy').mockResolvedValue({ id: 's1' });
  const { container } = render(RunScope, { study: { id: 's1' } });
  const button = container.querySelector('header button:last-of-type');
  expect(button.disabled).toBe(false);
  await fireEvent.click(button);
  expect(save).toHaveBeenCalledWith('s1', { run_scope: expect.objectContaining({ from: '', until: '' }) });
});
