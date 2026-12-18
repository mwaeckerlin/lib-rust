import { useText } from './shared-text';
import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { Portal } from '@headlessui/react';
import { DateField, MultiSelection } from './shared-fields';
import { MarkdownContent } from './shared-preview';
import { Crepe } from '@milkdown/crepe';
import { commandsCtx } from '@milkdown/kit/core';
import type { Ctx } from '@milkdown/kit/ctx';
import { undoCommand,redoCommand } from '@milkdown/kit/plugin/history';
import { renderToStaticMarkup } from 'react-dom/server';
import { Bold, Italic, Strikethrough, Code, Link, Table, CodeXml, List, ListOrdered, ListTodo, Quote, Minus, Undo2, Redo2, type LucideIcon } from 'lucide-react';
import '@milkdown/crepe/theme/common/style.css';

const toolbarIcon=(Icon:LucideIcon,label:string)=>renderToStaticMarkup(<Icon role="img" aria-label={label} aria-hidden={false}><title>{label}</title></Icon>);
export function MarkdownEditor({value,onChange,read,label}:{value:string;label:string;onChange:(text:string)=>void;read:React.MutableRefObject<(()=>string)|null>}){
  const t = useText();
  const root=useRef<HTMLDivElement>(null);const update=useRef(onChange);update.current=onChange;
  const [error,setError]=useState('');
  useEffect(()=>{if(!root.current)return;let active=true,ready=false,last=value,canonical=value;const crepe=new Crepe({root:root.current,defaultValue:value,features:{[Crepe.Feature.ImageBlock]:false,[Crepe.Feature.Latex]:false,[Crepe.Feature.BlockEdit]:false,[Crepe.Feature.Toolbar]:false,[Crepe.Feature.TopBar]:true},featureConfigs:{[Crepe.Feature.TopBar]:{
    headingOptions:[{label:t("Paragraph"),level:null},...[2,3,4,5,6].map(level=>({label:t("Heading {level}", { level }),level}))],
    boldIcon:toolbarIcon(Bold,t("Bold")),italicIcon:toolbarIcon(Italic,t("Italic")),strikethroughIcon:toolbarIcon(Strikethrough,t("Strikethrough")),codeIcon:toolbarIcon(Code,t("Inline code")),linkIcon:toolbarIcon(Link,t("Link")),tableIcon:toolbarIcon(Table,t("Table")),codeBlockIcon:toolbarIcon(CodeXml,t("Code block")),bulletListIcon:toolbarIcon(List,t("Bullet list")),orderedListIcon:toolbarIcon(ListOrdered,t("Numbered list")),taskListIcon:toolbarIcon(ListTodo,t("Task list")),quoteIcon:toolbarIcon(Quote,t("Quote")),hrIcon:toolbarIcon(Minus,t("Horizontal rule")),
    buildTopBar:builder=>{builder.addGroup('history',t("History")).addItem('undo',{icon:toolbarIcon(Undo2,t("Undo")),active:()=>false,onRun:(ctx:Ctx)=>{ctx.get(commandsCtx).call(undoCommand.key);}}).addItem('redo',{icon:toolbarIcon(Redo2,t("Redo")),active:()=>false,onRun:(ctx:Ctx)=>{ctx.get(commandsCtx).call(redoCommand.key);}});}
  }}});
    const current=()=>{if(!ready)return value;const markdown=crepe.getMarkdown();return markdown===canonical?value:markdown;};read.current=current;
    crepe.on(listener=>listener.markdownUpdated((_ctx,markdown)=>{if(active&&ready&&markdown!==last){last=markdown;update.current(markdown);}}));
    crepe.create().then(()=>{if(!active)return;canonical=crepe.getMarkdown();last=canonical;ready=true;}).catch(e=>{if(active)setError(t("The formatted editor could not load: {message}", { message: e.message }));});
    return()=>{active=false;if(read.current===current)read.current=null;void crepe.destroy();};
  },[]);
  return <>{error&&<p role="alert">{t(error)}</p>}<div ref={root} className="formatted-editor" aria-label={label} onKeyDown={event=>{const button=(event.target as Element).closest<HTMLButtonElement>('.milkdown-top-bar button');if(button&&(event.key==='Enter'||event.key===' ')){event.preventDefault();button.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,cancelable:true}));}}}/></>;
}

type Option = { id: string; title: string };
export type Field = { label: string; name?: string } & (
  | { kind: 'text' | 'textarea' | 'color'; value: string; change: (value: string) => void; required?: boolean; rows?: number; maxLength?: number; pattern?: string }
  | { kind: 'number'; value: number; change: (value: number) => void; minimum: number; maximum: number; required?: boolean; step?: number }
  | { kind: 'select'; value: string; change: (value: string) => void; options: Option[] }
  | { kind: 'date'; value: string | null; change: (value: string | null) => void; clearLabel?: string; clearText?: string; required?: boolean }
  | { kind: 'multiple'; value: string[]; change: (value: string[]) => void; options: Option[] }
  | { kind: 'checkbox'; value: boolean; change: (value: boolean) => void }
  | { kind: 'identifier'; value: string; change: (value: string) => void; placeholder: string; unlock: string; lock: string; hint: string }
);

function IdentifierField({ field }: { field: Extract<Field, { kind: 'identifier' }> }) {
  const id = useId();
  const [editing, setEditing] = useState(false);
  return <div className="identifier-field">
    <label data-field={field.label} htmlFor={id}>{field.label}</label>
    <input id={id} value={field.value} placeholder={field.placeholder} readOnly={!editing} onChange={event => field.change(event.target.value)}/>
    <button type="button" onClick={() => setEditing(!editing)}>{editing ? field.lock : field.unlock}</button>
    {editing && <small>{field.hint}</small>}
  </div>;
}

export function EditorField({ field, disabled }: { field: Field; disabled: boolean }) {
  if (field.kind === 'identifier') return <IdentifierField field={field}/>;
  if (field.kind === 'date') return <DateField label={field.label} clearLabel={field.clearLabel} clearText={field.clearText} required={field.required} value={field.value} onChange={field.change}/>;
  if (field.kind === 'multiple') return <MultiSelection label={field.label} disabled={disabled} value={field.value} options={field.options} onChange={field.change}/>;
  if (field.kind === 'checkbox') return <label data-field={field.label} className="check"><input type="checkbox" checked={field.value} onChange={event => field.change(event.target.checked)}/>{field.label}</label>;

  let control: ReactNode;
  if (field.kind === 'select') {
    control = <select name={field.name} value={field.value} onChange={event => field.change(event.target.value)}>
      {field.options.map(option => <option key={option.id} value={option.id}>{option.title}</option>)}
    </select>;
  } else if (field.kind === 'number') {
    control = <input type="number" name={field.name} min={field.minimum} max={field.maximum} step={field.step} required={field.required} value={field.value} onChange={event => field.change(Number(event.target.value))}/>;
  } else if (field.kind === 'textarea') {
    control = <textarea name={field.name} rows={field.rows} value={field.value} required={field.required} onChange={event => field.change(event.target.value)}/>;
  } else {
    control = <input type={field.kind} name={field.name} value={field.value} required={field.required} disabled={disabled} maxLength={field.maxLength} pattern={field.pattern} onChange={event => field.change(event.target.value)}/>;
  }
  return <label data-field={field.label}>{field.label}{control}</label>;
}

interface Versioned { version: number }
interface EditorLabels {
  create: string; edit: string; history: string; properties: string; discard: string;
  changed: string; save: string;
}
interface EditorProps<T extends Versioned> {
  initial: T;
  current?: T;
  readonly: boolean;
  focus?: string;
  labels: EditorLabels;
  fields: (value: T, change: (patch: Partial<T>) => void) => Field[];
  details: { text: (value: T) => string; set: (value: T, text: string) => T };
  history: (options: { value: T; canRestore: boolean; restore: (request: (value: T, baseline: T) => Promise<T>) => Promise<void> }) => ReactNode;
  onSave: (value: T, baseline: T) => Promise<T>;
  onAccepted: (value: T) => void;
  onClose: () => void;
}

export function RecordEditor<T extends Versioned>({ initial, current, readonly, focus, labels, fields, details, history, onSave, onAccepted, onClose }: EditorProps<T>) {
  const t = useText();
  const heading = useId();
  const dialog = useRef<HTMLDialogElement>(null);
  const detailsReader = useRef<(() => string) | null>(null);
  const [draft, setDraft] = useState(initial);
  const [baseline, setBaseline] = useState(initial);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [source, setSource] = useState(false);
  const [revisionView, setRevisionView] = useState(false);
  const [discard, setDiscard] = useState(false);
  const [editorKey, setEditorKey] = useState(0);
  const dirty = JSON.stringify(draft) !== JSON.stringify(baseline);
  const isNew = baseline.version === 0;
  const stale = current && current.version !== baseline.version;

  function snapshot() { return details.set(draft, detailsReader.current?.() ?? details.text(draft)); }
  function close() {
    if (busy) return;
    const value = snapshot();
    setDraft(value);
    if (JSON.stringify(value) !== JSON.stringify(baseline)) setDiscard(true);
    else onClose();
  }
  function replace(value: T) { setDraft(value); setBaseline(value); setEditorKey(key => key + 1); }
  async function save() {
    setError('');
    setBusy(true);
    const value = snapshot();
    setDraft(value);
    try { const saved = await onSave(value, baseline); replace(saved); onAccepted(saved); onClose(); }
    catch (failure) { setError((failure as Error).message); }
    finally { setBusy(false); }
  }
  async function restore(request: (value: T, baseline: T) => Promise<T>) {
    setBusy(true);
    try { const restored = await request(draft, baseline); replace(restored); onAccepted(restored); setRevisionView(false); }
    finally { setBusy(false); }
  }
  useEffect(() => {
    const element = dialog.current;
    element?.showModal();
    if (focus) element?.querySelector<HTMLInputElement>(`[name="${CSS.escape(focus)}"]`)?.focus();
    return () => element?.close();
  }, []);
  useEffect(() => {
    function prevent(event: BeforeUnloadEvent) {
      if (JSON.stringify(snapshot()) !== JSON.stringify(baseline)) event.preventDefault();
    }
    window.addEventListener('beforeunload', prevent);
    return () => window.removeEventListener('beforeunload', prevent);
  });

  return <dialog ref={dialog} className="task-editor" aria-labelledby={heading} onCancel={event => { event.preventDefault(); close(); }}>
    <header><h2 id={heading}>{isNew ? labels.create : labels.edit}</h2></header>
    {discard ? <section><p>{labels.discard}</p><button type="button" onClick={() => setDiscard(false)}>{t("Keep editing")}</button><button type="button" onClick={onClose}>{t("Discard changes")}</button></section> : <>
      {error && <p role="alert">{t(error)}</p>}
      {stale && <aside className="notice"><p>{labels.changed}</p><button type="button" disabled={busy} onClick={() => { replace(current); setError(''); }}>{t("Reload current version")}</button></aside>}
      <Portal.Group target={dialog}><form aria-busy={busy} onSubmit={event => { event.preventDefault(); void save(); }}>
        <fieldset disabled={readonly || busy} className="task-fields" aria-label={labels.properties}>
          {fields(draft, patch => setDraft(previous => ({ ...previous, ...patch }))).map(field => <EditorField key={field.label} field={field} disabled={readonly || busy}/>)}
        </fieldset>
        <section className="editor-content" inert={busy}>
          <div role="tablist" aria-label={t("Details editor")}>
            <button type="button" role="tab" aria-selected={!revisionView} onClick={() => { setDraft(snapshot()); setRevisionView(false); }}>{t("Details")}</button>
            <button type="button" role="tab" aria-selected={revisionView} disabled={isNew} onClick={() => { setDraft(snapshot()); setRevisionView(true); }}>{labels.history}</button>
          </div>
          {!revisionView && <div className="editor-mode"><button type="button" aria-pressed={source} onClick={() => { setDraft(snapshot()); setSource(!source); }}>{t("Markdown source")}</button></div>}
          {revisionView ? history({ value: draft, canRestore: !readonly && !dirty, restore }) :
            source ? <label className="source-editor">{t("Details Markdown")}<textarea className="markdown-source" value={details.text(draft)} readOnly={readonly} onChange={event => setDraft(details.set(draft, event.target.value))}/></label> :
            readonly ? <div className="markdown-preview" aria-label={t("Formatted details")}><MarkdownContent source={details.text(draft)}/></div> :
            <MarkdownEditor key={editorKey} label={t("Formatted details")} value={details.text(draft)} read={detailsReader} onChange={text => setDraft(previous => details.set(previous, text))}/>
          }
        </section>
        <footer><button type="submit" className="primary" disabled={readonly || busy}>{busy ? t("Saving") : labels.save}</button><button type="button" disabled={busy} onClick={close}>{t("Cancel")}</button>
          <span>{readonly ? t("Read-only access") : dirty ? t("Unsaved changes") : isNew ? labels.create : t("Version {version}", { version: draft.version })}</span>
        </footer>
      </form></Portal.Group>
    </>}
  </dialog>;
}
