import { useText } from './shared-text';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { MarkdownContent } from './shared-preview';

interface Revision { id: string; sequence: number; at: string }

export function PropertyChanges({ changes }: { changes: { label: string; before: ReactNode; after: ReactNode }[] }) {
  return <dl className="property-changes">{changes.map(change => <div key={change.label}><dt>{change.label}</dt><dd><del>{change.before}</del><ins>{change.after}</ins></dd></div>)}</dl>;
}

export function RevisionDocument({ title = '', description = '', details = '' }: { title?: string; description?: string; details?: string }) {
  const t = useText();
  return <>
    <label>{t("Historical title")}<input readOnly value={title}/></label>
    <label>{t("Historical description")}<textarea readOnly value={description}/></label>
    <label>{t("Historical details")}<textarea readOnly value={details}/></label>
    <div className="markdown-preview"><MarkdownContent source={details}/></div>
  </>;
}

interface Props<T> {
  label: string;
  feed: string;
  revision: number;
  pageSize: number;
  load: (before?: number) => Promise<T[]>;
  summary: (entry: T) => { title: string; actor: string; action: string; fields: string };
  detail: (entry: T) => ReactNode;
  restoreFields?: string[];
  fieldName?: (field: string) => string;
  restoreLabel?: string;
  onRestore?: (entry: T, fields: string[]) => Promise<void>;
  canRestore?: (entry: T) => boolean;
  error?: string;
}

export function RevisionHistory<T extends Revision>({ label, feed, revision, pageSize, load, summary, detail, restoreFields, fieldName, restoreLabel, onRestore, canRestore, error }: Props<T>) {
  const t = useText();
  const [items, setItems] = useState<T[]>([]);
  const [pending, setPending] = useState<T[] | null>(null);
  const [chosen, setChosen] = useState<T | null>(null);
  const [fields, setFields] = useState<string[]>([]);
  const [more, setMore] = useState(false);
  const [failure, setFailure] = useState('');
  const current = useRef(items);
  const loadingOlder = useRef(false);
  current.current = items;

  useEffect(() => {
    let alive = true;
    load().then(result => {
      if (!alive) return;
      if (current.current.length) {
        if (result[0]?.id !== current.current[0]?.id) setPending(result);
      } else {
        setItems(result);
        setMore(result.length === pageSize);
        setChosen(previous => previous ?? result[0] ?? null);
      }
    }).catch(reason => { if (alive) setFailure(reason.message); });
    return () => { alive = false; };
  }, [feed, revision]);

  async function moreItems() {
    const cursor = items.at(-1)?.sequence;
    if (cursor === undefined || loadingOlder.current) return;
    loadingOlder.current = true;
    try {
      const result = await load(cursor);
      if (current.current.at(-1)?.sequence !== cursor) return;
      setItems(previous => [...previous, ...result]);
      setMore(result.length === pageSize);
    } catch (reason) { setFailure(String(reason)); }
    finally { loadingOlder.current = false; }
  }

  function select(entry: T | null) { setChosen(entry); setFields([]); }

  async function restore() {
    if (!chosen || !onRestore) return;
    try { await onRestore(chosen, fields); select(null); }
    catch (reason) { setFailure(String(reason)); }
  }

  return <section className="history" aria-label={label}>
    {(failure || error) && <p role="alert">{failure || error}</p>}
    {pending && <aside className="history-pending"><button type="button" onClick={() => {
      setItems(pending); setMore(pending.length === pageSize); select(pending[0] ?? null); setPending(null);
    }}>{t("Show new revisions")}</button></aside>}
    <ol className="history-list">{items.map(entry => {
      const { title, actor, action, fields } = summary(entry);
      return <li key={entry.id}><button type="button" onClick={() => select(entry)} aria-pressed={chosen?.id === entry.id}>
        <time dateTime={entry.at}>{new Date(entry.at).toLocaleString()}</time><strong>{title}</strong><span>{actor}</span><span>{action}</span><span>{fields}</span>
      </button></li>;
    })}</ol>
    {!items.length && <p>{t("No saved revisions.")}</p>}
    {more && <button type="button" onClick={() => void moreItems()}>{t("Load older revisions")}</button>}
    {chosen && <section className="revision" aria-label={t("Historical revision")}>
      <h3>{t("Revision {sequence}", { sequence: chosen.sequence })}</h3><p>{summary(chosen).actor} · {new Date(chosen.at).toLocaleString()}</p>
      {detail(chosen)}
      {onRestore && restoreFields && canRestore?.(chosen) && <>
        <fieldset><legend>{t("Fields to restore")}</legend>{restoreFields.map(field => <label className="check" key={field}>
          <input type="checkbox" aria-label={t("Restore {field}", { field: fieldName?.(field) ?? field })} checked={fields.includes(field)} onChange={event => setFields(event.target.checked ? [...fields, field] : fields.filter(value => value !== field))}/>{fieldName?.(field.replaceAll('_', ' ')) ?? field.replaceAll('_', ' ')}
        </label>)}</fieldset>
        <button type="button" className="primary" disabled={!fields.length} onClick={() => void restore()}>{t("Restore selected fields")}</button>
        <button type="button" onClick={() => setFields(restoreFields)}>{restoreLabel}</button>
      </>}
    </section>}
  </section>;
}
export function RevisionSource({ actor, revision, actorLabel, revisionLabel }: {
  actor: string; revision?: ReactNode; actorLabel: string; revisionLabel: string;
}) {
  return <p>{actorLabel} {actor}. {revisionLabel} {revision}</p>;
}

export function JsonSnapshot({ value, summary }: { value: unknown; summary?: string }) {
  const content = <pre>{JSON.stringify(value, null, 2)}</pre>;
  return summary === undefined ? content : <details><summary>{summary}</summary>{content}</details>;
}

type RevisionGroup = {
  id: string;
  title: string;
  items: { id: string; reference: string; title: string; changes: Parameters<typeof PropertyChanges>[0]['changes'] }[];
};

export function RevisionGroups({ label, caption, groups, children }: {
  label: string; caption: string; groups: RevisionGroup[]; children?: ReactNode;
}) {
  return <section className="import-changes" aria-label={label}>
    <p>{caption}</p>
    {groups.map(group => <section key={group.id}><h4>{group.title}</h4>
      {group.items.map(item => <details key={item.id}>
        <summary><code>{item.reference}</code> {item.title}</summary>
        <PropertyChanges changes={item.changes}/>
      </details>)}
    </section>)}
    {children}
  </section>;
}
