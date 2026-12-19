import { useText } from './shared-text';
import { useEffect, useId, useLayoutEffect, useRef, useState, type HTMLAttributes, type ReactNode, type KeyboardEvent, type PointerEvent } from 'react';
import { GripVertical } from 'lucide-react';

export type Destination = { parent_id: string | null; before_id: string | null; target: string | null; position: 'before' | 'after' | 'inside' | 'root' };
const movePosition: Record<Destination['position'], string> = {
  before: '{title}: before {target}',
  after: '{title}: after {target}',
  inside: '{title}: inside {target}',
  root: '{title}: at {target}',
};
interface TreeItem { id: string; parent_id: string | null; title: string; order: number; reference: string; description?: string }
type Gesture<T> = { task: T; tasks: T[]; sequence: number; destination: Destination; pointer: number | null; x: number; y: number; started: boolean; valid: boolean };

export function descendants<T extends Pick<TreeItem, 'id' | 'parent_id'>>(items: T[], id: string | null): T[] {
  if (!id) return items;
  const retained = new Set([id]);
  for (let changed = true; changed;) {
    changed = false;
    for (const item of items) {
      if (item.parent_id && retained.has(item.parent_id) && !retained.has(item.id)) {
        retained.add(item.id);
        changed = true;
      }
    }
  }
  return items.filter(item => retained.has(item.id));
}

interface Props<T> {
  tasks: T[];
  selected: string | null;
  sequence: number;
  canEdit: boolean;
  moveAllowed: (task: T) => boolean;
  describe: (task: T) => {
    status: string;
    priority: string;
    metadata: { label: string; value: ReactNode }[];
    annotation?: string;
    date?: { value: string; label: string };
    anchor: HTMLAttributes<HTMLElement>;
  };
  labels: { list: string; empty: string; root: string; busy: string };
  onMove: (task: T, destination: Destination, sequence: number) => Promise<void>;
  onEdit: (task: T, titleOnly?: boolean) => void;
  onFocus: (id: string | null) => void;
  onContext: (task: T, x: number, y: number) => void;
}

export function HierarchyList<T extends TreeItem>({ tasks, selected, sequence, canEdit, moveAllowed, describe, labels, onMove, onEdit, onFocus, onContext }: Props<T>) {
  const t = useText();
  const instructions = useId();
  const [collapsed,setCollapsed]=useState<Set<string>>(()=>new Set());
  const [active,setActive]=useState<Gesture<T>|null>(null);const gesture=useRef<Gesture<T>|null>(null);const root=useRef<HTMLElement>(null);
  const [busy,setBusy]=useState(false);const [message,setMessage]=useState('');const click=useRef<ReturnType<typeof setTimeout>|undefined>(undefined);
  const focused=useRef<{element:HTMLButtonElement;task:string;handle:boolean}|null>(null);
  useLayoutEffect(()=>{const previous=focused.current;if(previous&&!previous.element.isConnected&&document.activeElement===document.body){root.current?.querySelector<HTMLButtonElement>(`[data-task-id="${CSS.escape(previous.task)}"] > .list-row .${previous.handle?'list-handle':'list-title'}`)?.focus({preventScroll:true});}},[tasks]);
  const available=tasks;
  function siblings(items:T[],parent:string|null,id?:string){return items.filter(task=>task.parent_id===parent&&task.id!==id).sort((a,b)=>a.order-b.order);}
  function publish(value:Gesture<T>|null){gesture.current=value;setActive(value?{...value}:null);}
  function initial(task:T,pointer:number|null,x=0,y=0):Gesture<T>{
    const peers=siblings(available,task.parent_id);const next=peers[peers.findIndex(peer=>peer.id===task.id)+1];
    return {task,tasks:available,sequence,destination:{parent_id:task.parent_id,before_id:next?.id??null,target:task.id,position:'before'},pointer,x,y,started:pointer===null,valid:true};
  }
  function destinationAt(x:number,y:number){
    const current=gesture.current;if(!current)return;
    const element=document.elementFromPoint(x,y);const row=element?.closest<HTMLElement>('[data-task-row]');
    current.valid=false;
    if(!row){if(element?.closest('[data-root-drop]'))current.destination={parent_id:null,before_id:null,target:null,position:'root'};else {publish(current);return;}}
    else {
      const task=current.tasks.find(task=>task.id===row.dataset.taskRow);if(!task||!moveAllowed(task)||descendants(current.tasks,current.task.id).some(child=>child.id===task.id)){publish(current);return;}
      const box=row.getBoundingClientRect();const fraction=(y-box.top)/box.height;
      if(fraction>=.25&&fraction<=.75)current.destination={parent_id:task.id,before_id:null,target:task.id,position:'inside'};
      else {const peers=siblings(current.tasks,task.parent_id,current.task.id);const after=peers[peers.findIndex(peer=>peer.id===task.id)+1];current.destination={parent_id:task.parent_id,before_id:fraction<.25?task.id:after?.id??null,target:task.id,position:fraction<.25?'before':'after'};}
    }
    current.valid=true;publish(current);
  }
  async function finish(){const current=gesture.current;publish(null);if(!current?.started)return;if(!current.valid){setMessage(t("Move cancelled. Choose a destination outside the moved branch."));return;}setBusy(true);try{await onMove(current.task,current.destination,current.sequence);setMessage(t("Moved {title}", { title: current.task.title }));}catch(error){setMessage((error as Error).message);}finally{setBusy(false);requestAnimationFrame(()=>root.current?.querySelector<HTMLButtonElement>(`[data-task-id="${CSS.escape(current.task.id)}"] > .list-row > .list-handle`)?.focus({preventScroll:true}));}}
  useEffect(()=>{
    function move(event:globalThis.PointerEvent){const current=gesture.current;if(!current||current.pointer!==event.pointerId)return;if(!current.started&&Math.hypot(event.clientX-current.x,event.clientY-current.y)<5)return;event.preventDefault();current.started=true;current.x=event.clientX;current.y=event.clientY;destinationAt(current.x,current.y);}
    function up(event:globalThis.PointerEvent){if(gesture.current?.pointer===event.pointerId)void finish();}
    function cancel(){publish(null);}
    window.addEventListener('pointermove',move,{passive:false});window.addEventListener('pointerup',up);window.addEventListener('pointercancel',cancel);
    return()=>{window.removeEventListener('pointermove',move);window.removeEventListener('pointerup',up);window.removeEventListener('pointercancel',cancel);clearTimeout(click.current);};
  },[onMove]);
  useEffect(()=>{
    if(active?.pointer===null||!active?.started)return;
    let frame:number;
    function scroll(){const current=gesture.current;const area=root.current?.closest('.work-area');if(current&&area){const box=area.getBoundingClientRect();const edge=40;const delta=current.y<box.top+edge?-10:current.y>box.bottom-edge?10:0;if(delta){area.scrollBy(0,delta);destinationAt(current.x,current.y);}}frame=requestAnimationFrame(scroll);}
    frame=requestAnimationFrame(scroll);return()=>cancelAnimationFrame(frame);
  },[active?.started,active?.pointer]);
  function pointerDown(event:PointerEvent<HTMLButtonElement>,task:T){if(event.button!==0||busy||!canEdit||!moveAllowed(task))return;event.preventDefault();event.currentTarget.focus();if(event.isTrusted)event.currentTarget.setPointerCapture(event.pointerId);publish(initial(task,event.pointerId,event.clientX,event.clientY));}
  function keyDown(event:KeyboardEvent<HTMLButtonElement>,task:T){
    if(!canEdit||busy||!moveAllowed(task))return;
    if(event.key==='Escape'){event.preventDefault();publish(null);setMessage(t("Move cancelled"));return;}
    if(!gesture.current){if(event.key===' '){event.preventDefault();publish(initial(task,null));setMessage(t("Moving {title}. Use arrows, Enter to save, Escape to cancel.", { title: task.title }));}return;}
    const current=gesture.current;if(current.task.id!==task.id)return;
    if(event.key==='Enter'||event.key===' '){event.preventDefault();void finish();return;}
    if(!['ArrowUp','ArrowDown','ArrowLeft','ArrowRight'].includes(event.key))return;event.preventDefault();
    const d=current.destination;const peers=siblings(current.tasks,d.parent_id,task.id);const at=d.before_id?peers.findIndex(peer=>peer.id===d.before_id):peers.length;
    if(event.key==='ArrowUp'&&at>0)current.destination={...d,before_id:peers[at-1].id,target:peers[at-1].id,position:'before'};
    if(event.key==='ArrowDown'&&at<peers.length)current.destination={...d,before_id:peers[at+1]?.id??null,target:peers[at].id,position:'after'};
    if(event.key==='ArrowRight'&&at>0)current.destination={parent_id:peers[at-1].id,before_id:null,target:peers[at-1].id,position:'inside'};
    if(event.key==='ArrowLeft'&&d.parent_id){const parent=current.tasks.find(item=>item.id===d.parent_id)!;const above=siblings(current.tasks,parent.parent_id,task.id);current.destination={parent_id:parent.parent_id,before_id:above[above.findIndex(item=>item.id===parent.id)+1]?.id??null,target:parent.id,position:'after'};}
    publish(current);
  }
  function titleClick(task:T){clearTimeout(click.current);click.current=setTimeout(()=>onFocus(task.id),300);}
  function branch(parent:string|null):ReactNode{
    return <ul>{siblings(available,parent).map(task=>{
      const info = describe(task);
      const children=siblings(available,task.id);const expanded=!collapsed.has(task.id);
      return <li key={task.id} data-task-id={task.id} data-reference={task.reference} data-parent={task.parent_id??''}>
        <div className="list-row" data-item-style="" data-status={info.status} data-priority={info.priority} data-task-row={task.id} data-selected={task.id===selected} data-drop={active?.valid&&active.destination.target===task.id?active.destination.position:undefined} data-moving={active?.task.id===task.id} onContextMenu={event=>{event.preventDefault();onContext(task,event.clientX,event.clientY);}} onDoubleClick={event=>{if(!(event.target as Element).closest('button'))onEdit(task);}}>
          <button className="list-handle" type="button" aria-label={t("Move {title}", { title: task.title })} aria-describedby={instructions} aria-pressed={active?.task.id===task.id} disabled={!canEdit||busy||!moveAllowed(task)} onPointerDown={event=>pointerDown(event,task)} onKeyDown={event=>keyDown(event,task)}><GripVertical aria-hidden="true"/></button>
          {children.length?<button className="list-expander" type="button" aria-label={t(expanded ? t("Collapse {title}") : t("Expand {title}"), { title: task.title })} aria-expanded={expanded} onClick={()=>setCollapsed(previous=>{const next=new Set(previous);if(next.has(task.id))next.delete(task.id);else next.add(task.id);return next;})}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={expanded?'M3 5 8 10 13 5':'M5 3 10 8 5 13'}/></svg></button>:<span className="list-expander-space"/>}
          <span className="markdown-entry">
            <span className="list-metadata">{info.metadata.map(field => <span className="task-meta-cell" key={field.label} title={field.label}>{field.value}</span>)}</span>
            <span {...info.anchor} className="list-content">
              <button className="list-title" type="button" aria-current={task.id===selected?'true':undefined} onClick={()=>titleClick(task)} onDoubleClick={()=>{clearTimeout(click.current);onEdit(task,true);}}>{task.title}</button>
              {task.description && <span className="list-description"> - {task.description}</span>}
              {info.annotation && <span className="list-owners"> {info.annotation}</span>}
            </span>
            {info.date && <time className="list-due" dateTime={info.date.value}>{info.date.label}</time>}
          </span>
        </div>{children.length>0&&expanded&&branch(task.id)}
      </li>;
    })}</ul>;
  }
  const destination=active?.destination;const target=available.find(task=>task.id===destination?.target);
  return <section ref={root} className="markdown-list" aria-label={labels.list} aria-busy={busy} onFocusCapture={event=>{const element=event.target as HTMLButtonElement;const task=element.closest<HTMLElement>('[data-task-id]')?.dataset.taskId;if(task&&element instanceof HTMLButtonElement)focused.current={element,task,handle:element.classList.contains('list-handle')};}} onBlurCapture={event=>{if(event.relatedTarget&&!event.currentTarget.contains(event.relatedTarget as Node))focused.current=null;}}>
    <p id={instructions} className="list-help">{t("Drag a handle to move a branch. Space picks up, arrows position, Enter saves, Escape cancels.")}</p>
    {available.length?branch(null):<p>{labels.empty}</p>}
    {canEdit&&<div className="list-root-drop" data-root-drop data-drop={destination?.position==='root'}>{labels.root}</div>}
    <p role="status" className="list-move-status">{active?.started
      ? active.valid
        ? t(movePosition[active.destination.position], { title: active.task.title, target: target?.title ?? labels.root })
        : t("Choose a destination outside the moved branch")
      : busy ? labels.busy : message}</p>
  </section>;
}
