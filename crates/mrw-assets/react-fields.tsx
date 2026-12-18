import { useText } from './shared-text';
import { useId, useState } from 'react'
import { Combobox, ComboboxButton, ComboboxInput, ComboboxOption, ComboboxOptions, Field, Label } from '@headlessui/react'
import { Check, ChevronDown, X } from 'lucide-react'

export function MultiSelection({label,value,options,disabled,onChange}:{label:string;value:string[];options:{id:string;title:string}[];disabled:boolean;onChange:(value:string[])=>void}) {
  const t = useText();
  const [query,setQuery]=useState('')
  const choices=options.filter(option=>option.title.toLocaleLowerCase().includes(query.toLocaleLowerCase()))
  return <Field className="multi-selection" disabled={disabled}>
    <Label data-field={label}>{label}</Label>
    <Combobox multiple value={value} onChange={onChange} onClose={()=>setQuery('')}>
      <div className="selection-control">
        <ul className="selection-values" aria-label={t("Selected {label}", { label: label.toLocaleLowerCase() })}>
          {value.map(id=><li key={id}><span>{options.find(option=>option.id===id)?.title??id}</span><button type="button" aria-label={t("Remove {label}", { label: options.find(option => option.id === id)?.title ?? id })} disabled={disabled} onClick={()=>onChange(value.filter(current=>current!==id))}><X aria-hidden="true"/></button></li>)}
        </ul>
        <div className="selection-search"><ComboboxInput aria-label={label} placeholder={t("Search {label}…", { label: label.toLocaleLowerCase() })} onChange={event=>setQuery(event.target.value)} /><ComboboxButton aria-label={t("Show {label}", { label: label.toLocaleLowerCase() })}><ChevronDown aria-hidden="true"/></ComboboxButton></div>
        <ComboboxOptions anchor="bottom start" className="selection-options" modal={false}>
          {choices.map(option=><ComboboxOption key={option.id} value={option.id}><Check aria-hidden="true"/><span>{option.title}</span></ComboboxOption>)}
          {!choices.length&&<p>{t("No matching entries")}</p>}
        </ComboboxOptions>
      </div>
    </Combobox>
  </Field>
}

/** A stored calendar date in the browser's short form; a stored value that is no calendar date is shown as stored. */
export function DateText({ text, date }: { text: string; date?: string }) {
  return <time dateTime={date}>{text}</time>;
}

export function shortDate(value:string){
  const date=new Date(`${value}T12:00:00`);
  return Number.isNaN(date.getTime())?value:new Intl.DateTimeFormat(navigator.language,{dateStyle:'short'}).format(date);
}

/** A calendar date in the local time zone, in the form used by a date input. */
export function dateString(date: Date) {
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
}

/** Shows the shortest shared-length ID prefix that distinguishes people with the same username. */
export function userLabel(user: { id: string; username: string }, users: readonly { id: string; username: string }[]) {
  const others = users.filter(other => other.username === user.username && other.id !== user.id);
  if (!others.length) return user.username;
  let length = 8;
  while (length < user.id.length && others.some(other => other.id.slice(0, length) === user.id.slice(0, length))) {
    length = Math.min(length + 4, user.id.length);
  }
  return `${user.id.slice(0, length)} · ${user.username}`;
}

export function DateField({ label, clearLabel, clearText, value, onChange, menu = false, required = false }: { label: string; clearLabel?: string; clearText?: string; value: string | null; onChange: (value: string | null) => void; menu?: boolean; required?: boolean }){
  const id=useId();
  return <div className="date-field">
    <label data-field={label} htmlFor={id}>{label}</label>
    {clearText && <button type="button" role={menu?'menuitem':undefined} aria-label={clearLabel} disabled={!value} onClick={()=>onChange(null)}>{clearText}</button>}
    <input id={id} type="date" value={value??''} required={required} onChange={event=>onChange(event.target.value||null)}/>
  </div>;
}
