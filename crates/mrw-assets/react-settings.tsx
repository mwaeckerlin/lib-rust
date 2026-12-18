import { useText } from './shared-text';
import { Fragment, useEffect, useState, type ReactNode } from 'react';
import { ArrowUp, ArrowDown, Plus, Trash2 } from 'lucide-react';
import { EditorField, type Field } from './shared-editor';

interface Versioned { version: number }

export function SettingsPanel<T extends Versioned>({ currentVersion, editable, description, load, save, onSaved, form }: {
  currentVersion: number;
  editable: boolean;
  description: string;
  load: () => Promise<T>;
  save: (value: T) => Promise<T>;
  onSaved: (value: T) => void;
  form: (value: T, update: (partial: Partial<T>) => void, busy: boolean) => ReactNode;
}) {
  const t = useText();
  const [draft, setDraft] = useState<T | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [saved, setSaved] = useState(false);

  async function reload() {
    try { setDraft(await load()); setError(''); }
    catch (reason) { setError((reason as Error).message); }
  }
  useEffect(() => { void reload(); }, []);

  function update(patch: Partial<T>) {
    setDraft(previous => previous && { ...previous, ...patch });
    setSaved(false);
  }
  async function submit(value: T) {
    setBusy(true);
    setError('');
    try { const result = await save(value); setDraft(result); onSaved(result); setSaved(true); }
    catch (reason) { setError((reason as Error).message); }
    finally { setBusy(false); }
  }

  const stale = draft && currentVersion !== draft.version;
  return <section className="settings" aria-label={t("Settings")}><h2>{t("Settings")}</h2>
    {draft && <p>{description}</p>}
    {error && <p role="alert">{t(error)}</p>}
    {!draft && !error && <p role="status">{t("Loading settings…")}</p>}
    {saved && <p role="status">{t("Settings saved")}</p>}
    {stale && <aside className="notice"><p>{t("Settings changed elsewhere. Your changes are retained.")}</p><button type="button" onClick={() => void reload()}>{t("Reload current settings")}</button></aside>}
    {draft && <form aria-busy={busy} onSubmit={event => { event.preventDefault(); void submit(draft); }}>
      {form(draft, update, busy)}
      <footer><button className="primary" disabled={!editable || busy || Boolean(stale)}>{t("Save settings")}</button></footer>
    </form>}
  </section>;
}

export function OrderedSettings<T>({ title, intro, disabled, rows, change, describe, create, addLabel, children }: {
  title: string;
  intro?: string;
  disabled: boolean;
  rows: T[];
  change: (rows: T[]) => void;
  describe: (row: T, update: (patch: Partial<T>) => void) => { label: string; fields: Field[]; detail?: ReactNode };
  create: () => T;
  addLabel: string;
  children?: ReactNode;
}) {
  const t = useText();
  function move(index: number, delta: number) {
    const items = [...rows];
    [items[index], items[index + delta]] = [items[index + delta], items[index]];
    change(items);
  }
  return <fieldset disabled={disabled}><legend>{title}</legend>{intro && <p>{intro}</p>}
    <div className="settings-rows">{rows.map((row, index) => {
      const { label, fields, detail } = describe(row, patch => change(rows.map((item, at) => at === index ? { ...item, ...patch } : item)));
      const content = <div className="settings-row">
        {fields.map(field => <EditorField key={field.label} field={field} disabled={disabled}/>)}
        <span className="settings-order">
          <button type="button" aria-label={t("Move {label} up", { label })} disabled={index === 0} onClick={() => move(index, -1)}><ArrowUp aria-hidden="true"/></button>
          <button type="button" aria-label={t("Move {label} down", { label })} disabled={index === rows.length - 1} onClick={() => move(index, 1)}><ArrowDown aria-hidden="true"/></button>
          <button type="button" aria-label={t("Remove {label}", { label })} onClick={() => change(rows.filter((_, at) => at !== index))}><Trash2 aria-hidden="true"/></button>
        </span>
      </div>;
      return detail ? <section className="settings-role" key={index}>{content}{detail}</section> : <Fragment key={index}>{content}</Fragment>;
    })}</div>
    {children}
    <button type="button" onClick={() => change([...rows, create()])}><Plus aria-hidden="true"/>{addLabel}</button>
  </fieldset>;
}

export function PermissionGrid({ role, resources, actions, enabled, change }: {
  role: string;
  resources: { id: string; label: string }[];
  actions: { id: string; label: string }[];
  enabled: string[];
  change: (permissions: string[]) => void;
}) {
  const t = useText();
  return <div className="permission-grid" role="group" aria-label={t("{role} permissions", { role })}>
    <span/>{actions.map(action => <span key={action.id}>{action.label}</span>)}
    {resources.map(resource => <div className="permission-row" key={resource.id}><span>{resource.label}</span>{actions.map(action => {
      const key = `${resource.id}.${action.id}`;
      return <label key={key}><input type="checkbox" aria-label={t("{role} {resource} {action}", { role, resource: t(resource.id), action: t(action.id) })} checked={enabled.includes(key)}
        onChange={event => change(event.target.checked ? [...enabled, key] : enabled.filter(value => value !== key))}/></label>;
    })}</div>)}
  </div>;
}
