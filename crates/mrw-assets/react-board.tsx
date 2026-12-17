import { Fragment, useEffect, useRef, type HTMLAttributes, type ReactNode } from 'react';

interface Item {
  id: string;
  title: string;
  status: string;
  priority: string;
  description?: string;
  metadata: { label: string; value: ReactNode }[];
  notice?: string;
  annotation?: string;
  openChildrenLabel: string;
  children: Pick<Item, 'id' | 'title' | 'status' | 'priority' | 'anchor'>[];
  anchor: HTMLAttributes<HTMLElement>;
}

interface Actions {
  editable: boolean;
  edit: (id: string) => void;
  open: (id: string) => void;
  context: (id: string, x: number, y: number) => void;
}

const singleClickWait = 500;

function ItemCard({ item, actions, cardTestId }: { item: Item; actions: Actions; cardTestId?: string }) {
  const pending = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const dragging = useRef(false);
  const editAction = useRef(actions.edit);
  editAction.current = actions.edit;
  function cancelClick() { clearTimeout(pending.current); pending.current = undefined; }
  useEffect(() => cancelClick, []);
  function edit() { cancelClick(); editAction.current(item.id); }
  function open() { cancelClick(); if (item.children.length) actions.open(item.id); else edit(); }

  return <article {...item.anchor} data-testid={cardTestId} className="task-card" data-item-style=""
    data-status={item.status} data-priority={item.priority} draggable={actions.editable}
    onDragStart={event => { cancelClick(); dragging.current = true; event.dataTransfer.setData('text/plain', item.id); }}
    onDragEnd={() => { dragging.current = false; }}
    onContextMenu={event => { event.preventDefault(); cancelClick(); actions.context(item.id, event.clientX, event.clientY); }}
    onClick={event => {
      if (dragging.current) return;
      if (event.detail === 0) return edit();
      cancelClick();
      if (event.detail === 1) pending.current = setTimeout(edit, singleClickWait);
    }}
    onDoubleClick={event => { event.preventDefault(); open(); }}>
    <header className="card-heading"><button type="button" className="card-title">{item.title}</button></header>
    {item.description && <p>{item.description}</p>}
    <dl>{item.metadata.map(field => <Fragment key={field.label}><dt>{field.label}</dt><dd>{field.value}</dd></Fragment>)}</dl>
    {item.notice && <p>{item.notice}</p>}
    {item.annotation && <p className="owners">{item.annotation}</p>}
    {item.children.length > 0 && <div className="card-children" role="link" tabIndex={0} aria-label={item.openChildrenLabel}
      onClick={event => { event.stopPropagation(); open(); }} onDoubleClick={event => event.stopPropagation()}
      onKeyDown={event => {
        if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); event.stopPropagation(); open(); }
      }}><ul>{item.children.map(child => <li {...child.anchor} key={child.id} data-item-style=""
        data-status={child.status} data-priority={child.priority}>{child.title}</li>)}</ul></div>}
  </article>;
}

export function WorkflowBoard({ label, columns, actions, onMove, cardTestId, columnTestId }: {
  label: string;
  columns: { id: string; label: string; items: Item[] }[];
  actions: Actions;
  onMove: (id: string, status: string) => void;
  cardTestId?: string;
  columnTestId?: (id: string) => string;
}) {
  return <section className="board" aria-label={label}>
    {columns.map(column => <section key={column.id} data-testid={columnTestId?.(column.id)} data-status={column.id}
      className="board-column" data-empty={!column.items.length}
      onDragOver={event => { if (actions.editable) event.preventDefault(); }}
      onDrop={event => { event.preventDefault(); if (actions.editable) onMove(event.dataTransfer.getData('text/plain'), column.id); }}>
      <h2>{column.label} <small>{column.items.length}</small></h2>
      {column.items.map(item => <ItemCard key={item.id} item={item} actions={actions} cardTestId={cardTestId}/>)}
    </section>)}
  </section>;
}
