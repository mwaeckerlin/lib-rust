import { useText } from './shared-text';
import { useEffect, useState, type ReactNode } from 'react';
import { EditorField, type Field } from './shared-editor';

interface PlannerLabels {
  title: string; intro: string; edit: string; create: string; save: string; changed: string; reload: string;
}

interface Props<T> {
  entries: T[];
  sequence: number;
  editable: boolean;
  labels: PlannerLabels;
  create: () => T;
  describe: (item: T) => { metadata: ReactNode; description?: string };
  fields: (value: T, change: (patch: Partial<T>) => void) => Field[];
  onSave: (value: T, baseline: number) => Promise<void>;
}

export function PlanningPanel<T extends { id: string; title: string }>({ entries, sequence, editable, labels, create, describe, fields, onSave }: Props<T>) {
  const t = useText();
  const [draft, setDraft] = useState(create);
  const [original, setOriginal] = useState(draft);
  const [baseline, setBaseline] = useState(sequence);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const dirty = JSON.stringify(draft) !== JSON.stringify(original);

  function start(value: T) { setDraft(value); setOriginal(value); setBaseline(sequence); setError(''); }
  useEffect(() => { if (!draft.id && !dirty && sequence !== baseline) setBaseline(sequence); }, [sequence, dirty, baseline, draft.id]);

  async function save() {
    setError('');
    setBusy(true);
    try { await onSave(draft, baseline); start(create()); }
    catch (failure) { setError((failure as Error).message); }
    finally { setBusy(false); }
  }

  return <section className="sprint-planning">
    <section><h2>{labels.title}</h2><p>{labels.intro}</p><ul>{entries.map(entry => {
      const item = describe(entry);
      return <li key={entry.id}><strong>{entry.title}</strong><span>{item.metadata}</span><p>{item.description}</p>
        <button type="button" disabled={busy} onClick={() => start(entry)}>{labels.edit} {entry.title}</button></li>;
    })}</ul></section>
    <form aria-busy={busy} onSubmit={event => { event.preventDefault(); void save(); }}>
      <h2>{draft.id ? labels.edit : labels.create}</h2>
      {error && <p role="alert">{t(error)}</p>}
      {(dirty || draft.id) && sequence !== baseline && <aside className="notice"><p>{labels.changed}</p>
        <button type="button" disabled={busy} onClick={() => start(entries.find(entry => entry.id === draft.id) ?? create())}>{labels.reload}</button>
      </aside>}
      <fieldset disabled={!editable || busy}>
        {fields(draft, patch => setDraft(previous => ({ ...previous, ...patch }))).map(field => <EditorField key={field.label} field={field} disabled={!editable || busy}/>)}
        <footer><button className="primary">{busy ? t("Saving") : labels.save}</button><button type="button" onClick={() => start(create())}>{labels.create}</button></footer>
      </fieldset>
    </form>
  </section>;
}
