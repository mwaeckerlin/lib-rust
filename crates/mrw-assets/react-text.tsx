import { createContext, useContext, type ReactNode } from 'react';

type Arguments = Readonly<Record<string, string | number>>;
type Translate = (source: string, args?: Arguments) => string;

export function interpolate(source: string, args: Arguments = {}) {
  return source.replace(/\{([a-zA-Z]\w*)\}/g, (placeholder, name) => Object.hasOwn(args, name) ? String(args[name]) : placeholder);
}

const Messages = createContext<Translate>(interpolate);

export function MessageProvider({ messages, children }: { messages: Readonly<Record<string, string>>; children: ReactNode }) {
  return <Messages.Provider value={(source, args) => interpolate(Object.hasOwn(messages, source) ? messages[source] : source, args)}>
    {children}
  </Messages.Provider>;
}

export function useText() {
  return useContext(Messages);
}

/** Reads the preference stored by the shared browser header. */
export function headerLanguage() {
  try {
    return localStorage.getItem('mrw-ui.language') ?? 'en';
  } catch {
    return 'en';
  }
}
