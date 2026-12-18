import { useText } from './shared-text';
import { useEffect, useId, useLayoutEffect, useRef, type ComponentProps, type ReactNode, type Ref } from 'react';
import { PanelLeftClose, PanelLeftOpen, type LucideIcon } from 'lucide-react';
import { EditorField, type Field } from './shared-editor';

interface HeaderHandle { update(value: string): void; free(): void }
interface HeaderModule {
  default(): Promise<unknown>;
  mount_header(host: HTMLElement, home: string, icon: string, model: string, logout: () => void, language?: string, languageChanged?: (code: string) => void): HeaderHandle;
}
const headers = new Map<string, Promise<HeaderModule>>();
function loadHeader(moduleUrl: string) {
  let requested = headers.get(moduleUrl);
  if (!requested) {
    requested = import(/* @vite-ignore */ moduleUrl).then(async (module: HeaderModule) => {
      await module.default();
      return module;
    }).catch(error => { headers.delete(moduleUrl); throw error; });
    headers.set(moduleUrl, requested);
  }
  return requested;
}

export function SharedHeader({ moduleUrl, home, icon, model, logout, failed, language, languageChanged }: {
  moduleUrl: string; home: string; icon: string; model: unknown; logout: () => void; failed: (error: unknown) => void; language?: string; languageChanged?: (code: string) => void;
}) {
  const host = useRef<HTMLDivElement>(null);
  const header = useRef<HeaderHandle | null>(null);
  const value = JSON.stringify(model);
  const latest = useRef({ value, logout, failed, language, languageChanged });
  latest.current = { value, logout, failed, language, languageChanged };
  useEffect(() => {
    let mounted = true;
    loadHeader(moduleUrl).then(module => {
      if (mounted && host.current) {
        header.current = module.mount_header(host.current, home, icon, latest.current.value, () => latest.current.logout(), latest.current.language,
          latest.current.languageChanged ? code => latest.current.languageChanged?.(code) : undefined);
      }
    }).catch(error => { if (mounted) latest.current.failed(error); });
    return () => { mounted = false; header.current?.free(); header.current = null; };
  }, [moduleUrl, home, icon]);
  useEffect(() => { header.current?.update(value); }, [value]);
  return <div className="header-host" ref={host}/>;
}

export function SessionEntry({ title, status, failure, retry, signOut }: {
  title?: string; status?: string; failure?: string; retry?: { href: string; label: string }; signOut?: { href: string; label: string };
}) {
  return <main className="entry">
    {title && <h1>{title}</h1>}
    {status && <p role="status">{status}</p>}
    {failure && <p role="alert">{failure}</p>}
    {retry && <a className="button primary" href={retry.href}>{retry.label}</a>}
    {signOut && <a className="button" href={signOut.href}>{signOut.label}</a>}
  </main>;
}

export const narrowWorkspace = () => matchMedia('(max-width:48rem)');

export function Workspace({ navigation, sidebar, sidebarOpen, sidebarLabel, sidebarStatus, toggleSidebar, heading, messages, overlays, children }: {
  navigation: ReactNode; sidebar: ReactNode; sidebarOpen: boolean; sidebarLabel: string;
  sidebarStatus?: string; toggleSidebar: (open: boolean) => void; heading: ReactNode; messages?: ReactNode; overlays?: ReactNode; children: ReactNode;
}) {
  const t = useText();
  const collapse = useRef(toggleSidebar);
  collapse.current = toggleSidebar;
  useEffect(() => {
    const media = narrowWorkspace();
    const responsive = (event: MediaQueryListEvent) => { if (event.matches) collapse.current(false); };
    media.addEventListener('change', responsive);
    return () => media.removeEventListener('change', responsive);
  }, []);
  return <div className="app-layout" data-workspace-content>{navigation}
    <div className="application app-main" data-sidebar-open={sidebarOpen}>
      <aside className="project-sidebar" aria-label={sidebarLabel} hidden={!sidebarOpen}>
        <div className="sidebar-heading"><WorkspaceButton label={t("Collapse sidebar")} title={t("Collapse sidebar")} icon={PanelLeftClose} onClick={() => toggleSidebar(false)}/></div>
        <div className="sidebar-content">{sidebar}</div>
        {sidebarStatus && <footer className="sidebar-footer"><small>{sidebarStatus}</small></footer>}
      </aside>
      <main className="workspace">
        <header className="workspace-heading">{!sidebarOpen && <WorkspaceButton label={t("Expand sidebar")} title={t("Expand sidebar")} icon={PanelLeftOpen} onClick={() => toggleSidebar(true)}/>}
          {heading}
        </header>
        {messages}
        <div className="work-area">{children}</div>
      </main>
      {overlays}
    </div>
  </div>;
}

export function WorkspaceButton({ text, label, title, icon: Icon, disabled, hidden, primary, menu, onClick }: {
  text?: string; label?: string; title?: string; icon?: LucideIcon; disabled?: boolean; hidden?: boolean; primary?: boolean; menu?: boolean; onClick: () => void;
}) {
  return <button type="button" className={primary ? 'primary' : undefined} role={menu ? 'menuitem' : undefined} aria-label={label} title={title} disabled={disabled} hidden={hidden} onClick={onClick}>
    {Icon && <Icon aria-hidden="true"/>}{text}
  </button>;
}

type Choice = { id: string; title: string };
type ToolbarAction = { id: string } & ComponentProps<typeof WorkspaceButton>;

export function WorkspaceToolbar({ variant, actions }: { variant: 'selection' | 'document'; actions: ToolbarAction[] }) {
  return <div className={variant === 'selection' ? 'project-actions' : 'file-actions'}>
    {actions.map(({ id, ...button }) => <WorkspaceButton key={id} {...button}/>)}
  </div>;
}

export function WorkspaceFilePicker({ input, accept, label, onPick, pending }: {
  input: Ref<HTMLInputElement>; accept: string; label: string; onPick: (file: File) => void; pending?: string;
}) {
  return <>
    <input ref={input} type="file" hidden aria-label={label} accept={accept}
      onChange={event => { const file = event.target.files?.[0]; if (file) onPick(file); }}/>
    {pending && <p role="status">{pending}</p>}
  </>;
}

export function WorkspaceExport({ title, hidden, options, actions }: {
  title: string; hidden: boolean; options: ComponentProps<typeof WorkspaceSelect>; actions: ToolbarAction[];
}) {
  return <details className="image-actions" hidden={hidden}>
    <summary>{title}</summary><WorkspaceSelect {...options}/>
    {actions.map(({ id, ...button }) => <WorkspaceButton key={id} {...button}/>)}
  </details>;
}

export function WorkspaceSelect({ label, accessibleLabel, value, options, disabled, onChange, className }: {
  label?: string; accessibleLabel?: string; value: string; options: Choice[]; disabled?: boolean; onChange: (value: string) => void; className?: string;
}) {
  const select = <select aria-label={accessibleLabel} value={value} disabled={disabled} onChange={event => onChange(event.target.value)}>
    {options.map(option => <option key={option.id} value={option.id}>{option.title}</option>)}
  </select>;
  return label ? <label className={className}>{label}{select}</label> : select;
}

export function WorkspaceFilters({ searchLabel, search, onSearch, fields }: {
  searchLabel: string; search: string; onSearch: (value: string) => void; fields: Field[];
}) {
  const t = useText();
  return <form className="filters" onSubmit={event => event.preventDefault()}>
    <label>{searchLabel}<input type="search" value={search} onChange={event => onSearch(event.target.value)}/></label>
    <details><summary>{t("Filters")}</summary><div className="filter-fields">
      {fields.map(field => <EditorField key={field.label} field={field} disabled={false}/>)}
    </div></details>
  </form>;
}

export function Breadcrumbs({ label, reference, root, items, current, parent, onSelect, onEdit, onContext }: {
  label: string; reference: string; root: string; items: Choice[]; current: string | null;
  parent: string | null; onSelect: (id: string | null) => void; onEdit: (id: string) => void; onContext: (id: string, x: number, y: number) => void;
}) {
  const t = useText();
  return <nav className="breadcrumbs" aria-label={label} data-reference={reference}>
    <div className="breadcrumb-buttons">
      <WorkspaceButton text={root} onClick={() => onSelect(null)}/>
      {items.map(item => <button type="button" key={item.id} onClick={() => onSelect(item.id)} onDoubleClick={() => onEdit(item.id)}
        onContextMenu={event => { event.preventDefault(); onContext(item.id, event.clientX, event.clientY); }}>{item.title}</button>)}
    </div>
    <div className="mobile-hierarchy">
      <WorkspaceButton text={t("Up")} label={t("Parent level")} disabled={!current} onClick={() => onSelect(parent)}/>
      <WorkspaceSelect accessibleLabel={t("Task level")} value={current ?? ''} options={[{ id: '', title: root }, ...items]} onChange={id => onSelect(id || null)}/>
    </div>
  </nav>;
}

export function WorkspaceMessage({ text, status, dismiss }: { text: string; status?: boolean; dismiss: () => void }) {
  const t = useText();
  return <p className="workspace-message" role={status ? 'status' : 'alert'}>{text}<button type="button" onClick={dismiss}>{t("Dismiss")}</button></p>;
}

export function WorkspaceEmpty({ title, description }: { title: string; description: string }) {
  return <section className="empty"><h2>{title}</h2><p>{description}</p></section>;
}

export function WorkspaceAssignments({ title, description, pending, entries }: {
  title: string; description: string; pending?: string;
  entries: ({ id: string } & ComponentProps<typeof WorkspaceSelect>)[];
}) {
  return <section className="members"><h2>{title}</h2><p>{description}</p>
    {pending ? <p role="status">{pending}</p> : entries.map(({ id, ...field }) => <WorkspaceSelect key={id} {...field}/>)}
  </section>;
}

export function ViewPane({ hidden, host, children }: { hidden: boolean; host?: Ref<HTMLDivElement>; children?: ReactNode }) {
  return <div className={host ? 'view-pane' : undefined} ref={host} hidden={hidden}>{children}</div>;
}

export function MountedViewPane<State>({ hidden, identity, mount, readState }: {
  hidden: boolean;
  identity: string;
  mount: (host: HTMLDivElement) => { update: (state: State) => void; dispose: () => void };
  readState: () => State;
}) {
  const host = useRef<HTMLDivElement>(null);
  const panel = useRef<ReturnType<typeof mount> | null>(null);
  const latestMount = useRef(mount);
  latestMount.current = mount;
  useEffect(() => {
    if (!host.current) return;
    const current = latestMount.current(host.current);
    panel.current = current;
    return () => { current.dispose(); panel.current = null; };
  }, [identity]);
  useEffect(() => { panel.current?.update(readState()); }, [identity, readState]);
  return <ViewPane host={host} hidden={hidden}/>;
}

export function ContextFields({ title, disabled, action, fields, children }: {
  title: string; disabled: boolean; action: ComponentProps<typeof WorkspaceButton>; fields: Field[]; children?: ReactNode;
}) {
  return <fieldset disabled={disabled}><legend>{title}</legend><WorkspaceButton {...action} menu/>
    {fields.map(field => <EditorField key={field.label} field={field} disabled={disabled}/>)}
    {children}
  </fieldset>;
}

export function ContextActions({ label, title, x, y, dismiss, children }: {
  label: string; title: string; x: number; y: number; dismiss: () => void; children: ReactNode;
}) {
  const t = useText();
  const box = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const node = box.current;
    if (!node) return;
    const position = () => {
      const { width, height } = node.getBoundingClientRect();
      node.style.setProperty('--menu-x', Math.max(0, x > innerWidth - width ? x - width : x) + 'px');
      node.style.setProperty('--menu-y', Math.max(0, y > innerHeight - height ? y - height : y) + 'px');
    };
    position();
    const observer = new ResizeObserver(position);
    observer.observe(node);
    return () => observer.disconnect();
  }, [x, y]);
  useEffect(() => { box.current?.focus(); }, [x, y, title]);
  return <div className="context-menu" ref={box} role="menu" tabIndex={-1} aria-label={label}
    onKeyDown={event => { if (event.key === 'Escape') dismiss(); }}
    onBlur={event => { if (!event.currentTarget.contains(event.relatedTarget as Node)) dismiss(); }}>
    <strong>{title}</strong>{children}<button type="button" onClick={dismiss}>{t("Close menu")}</button>
  </div>;
}

export function WorkspaceDialog({ title, headingId, description, busy, error, recovery, submitLabel, onSubmit, onCancel, children }: {
  title: string; busy: boolean; error: string; recovery?: { label: string; onClick: () => void };
  headingId?: string; description?: string; submitLabel: string; onSubmit: () => void; onCancel: () => void; children?: ReactNode;
}) {
  const t = useText();
  const dialog = useRef<HTMLDialogElement>(null);
  const generatedHeading = useId();
  const heading = headingId ?? generatedHeading;
  useEffect(() => { dialog.current?.showModal(); }, []);
  return <dialog ref={dialog} className="project-dialog" aria-labelledby={heading}
    onCancel={event => { if (busy) event.preventDefault(); else onCancel(); }}>
    <form aria-busy={busy} onSubmit={event => { event.preventDefault(); onSubmit(); }}>
      <h2 id={heading}>{title}</h2>
      {description && <p>{description}</p>}
      {error && <p role="alert">{error}{recovery && <WorkspaceButton text={recovery.label} onClick={recovery.onClick} disabled={busy}/>}</p>}
      {children}
      <footer><button className="primary" disabled={busy}>{submitLabel}</button><WorkspaceButton text={t("Cancel")} onClick={onCancel} disabled={busy}/></footer>
    </form>
  </dialog>;
}
