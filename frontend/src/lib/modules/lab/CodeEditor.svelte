<script>
  // A plain code editor for the sandbox scripts: the CodeMirror core the chart script editor
  // already ships (line numbers, undo, Tab indents), without its Pine language, compiler and
  // completion, which do not apply to Python.
  import { onMount, onDestroy } from 'svelte';
  import { EditorState } from '@codemirror/state';
  import { EditorView, keymap, lineNumbers, highlightActiveLine } from '@codemirror/view';
  import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
  import { indentUnit } from '@codemirror/language';

  // props: value (bindable), readonly, label (aria)
  let { value = $bindable(''), readonly = false, label = '' } = $props();

  let host;
  let view = null;

  const theme = EditorView.theme({
    '&': { height: '100%', background: 'var(--bg-sunken)', color: 'var(--text-primary)', fontSize: 'var(--text-13)' },
    '.cm-content': { fontFamily: 'var(--font-mono)', caretColor: 'var(--text-primary)' },
    '.cm-gutters': { background: 'var(--bg-sunken)', color: 'var(--text-muted)', border: 'none' },
    '.cm-activeLine': { background: 'var(--bg-subtle)' },
    '.cm-activeLineGutter': { background: 'var(--bg-subtle)' },
    '&.cm-focused': { outline: 'none', background: 'var(--focus-bg)' }
  });

  onMount(() => {
    view = new EditorView({
      parent: host,
      state: EditorState.create({
        doc: value,
        extensions: [
          lineNumbers(),
          history(),
          highlightActiveLine(),
          indentUnit.of('    '),
          keymap.of([indentWithTab, ...defaultKeymap, ...historyKeymap]),
          theme,
          EditorState.readOnly.of(readonly),
          EditorView.contentAttributes.of({ 'aria-label': label, spellcheck: 'false' }),
          EditorView.updateListener.of((u) => {
            if (u.docChanged) value = u.state.doc.toString();
          })
        ]
      })
    });
  });

  // A value set from outside replaces the document.
  $effect(() => {
    const v = value;
    if (view && v !== view.state.doc.toString()) {
      view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: v } });
    }
  });

  onDestroy(() => view?.destroy());
</script>

<div class="editor" bind:this={host}></div>

<style>
  .editor {
    height: 320px;
    border-radius: var(--radius-md);
    overflow: hidden;
  }
  .editor :global(.cm-editor) {
    height: 100%;
  }
</style>
