//! A bounded cache of display reads, with optional persistence for a verified browser session.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};

#[derive(Clone, Deserialize, Serialize)]
pub struct Entry {
    pub body: String,
    pub observed_at: f64,
}

// Relative time ranges can produce a new key on every request. Bound both the number of
// entries and the memory used by large responses.
const MAX_ENTRIES: usize = 512;
const MAX_BYTES: usize = 12 * 1024 * 1024;
const MAX_PERSISTED_ENTRY_BYTES: usize = 2 * 1024 * 1024;

#[derive(Default)]
struct Memory {
    entries: VecDeque<(String, Entry)>,
    bytes: usize,
}

impl Memory {
    fn remove(&mut self, path: &str) {
        if let Some(index) = self.entries.iter().position(|(key, _)| key == path) {
            self.bytes -= self.entries.remove(index).unwrap().1.body.len();
        }
    }

    fn insert(&mut self, path: &str, entry: Entry) {
        self.remove(path);
        if entry.body.len() > MAX_BYTES { return; }
        self.bytes += entry.body.len();
        self.entries.push_back((path.to_owned(), entry));
        while self.entries.len() > MAX_ENTRIES || self.bytes > MAX_BYTES {
            self.bytes -= self.entries.pop_front().unwrap().1.body.len();
        }
    }
}

/// Stores the latest response per key and tracks which reads currently use a cached response.
pub struct ReadCache {
    prefix: fn() -> String,
    scope: fn() -> Option<String>,
    allows: fn(&str) -> bool,
    memory: RefCell<Memory>,
    served: ArcRwSignal<HashMap<String, f64>>,
}

impl ReadCache {
    /// The prefix must identify the installation. The application calls `switch` when its session
    /// changes, admits only display keys, and supplies a verified scope to enable persistence.
    pub fn new(prefix: fn() -> String, scope: fn() -> Option<String>, allows: fn(&str) -> bool) -> Self {
        Self { prefix, scope, allows, memory: RefCell::default(), served: ArcRwSignal::new(HashMap::new()) }
    }

    fn storage_key(&self, path: &str) -> Option<String> {
        if !(self.allows)(path) { return None; }
        let scope = (self.scope)()?;
        Some(format!("{}{scope}:{path}", (self.prefix)()))
    }

    /// Clears tab memory and any stored responses belonging to a previous session.
    pub fn switch(&self, scope: Option<&str>) {
        *self.memory.borrow_mut() = Memory::default();
        self.served.set(HashMap::new());
        let prefix = (self.prefix)();
        let keep = scope.map(|scope| format!("{prefix}{scope}:"));
        for storage in storage() {
            for index in (0..storage.length().unwrap_or_default()).rev() {
                if let Ok(Some(key)) = storage.key(index)
                    && key.starts_with(&prefix)
                    && !keep.as_ref().is_some_and(|namespace| key.starts_with(namespace)) {
                    let _ = storage.remove_item(&key);
                }
            }
        }
    }

    pub fn store(&self, path: &str, entry: Entry) {
        if !(self.allows)(path) { return; }
        if let Some(key) = self.storage_key(path)
            && let Ok(json) = serde_json::to_string(&entry)
            && json.len() <= MAX_PERSISTED_ENTRY_BYTES
            && let Some(namespace) = key.strip_suffix(path) {
            let _ = storage().any(|storage| persist(&storage, &key, namespace, &json));
        }
        self.memory.borrow_mut().insert(path, entry);
    }

    pub fn forget(&self, path: &str) {
        self.memory.borrow_mut().remove(path);
        if let Some(key) = self.storage_key(path) {
            for storage in storage() { let _ = storage.remove_item(&key); }
        }
        self.served(path, None);
    }

    pub fn last_at(&self, path: &str) -> Option<f64> {
        if !(self.allows)(path) { return None; }
        self.memory.borrow().entries.iter().find(|(key, _)| key == path).map(|(_, entry)| entry.observed_at)
            .or_else(|| self.get(path).map(|entry| entry.observed_at))
    }

    pub fn get(&self, path: &str) -> Option<Entry> {
        if !(self.allows)(path) { return None; }
        self.memory.borrow().entries.iter().find(|(key, _)| key == path).map(|(_, entry)| entry.clone())
            .or_else(|| {
                let key = self.storage_key(path)?;
                storage().find_map(|storage| {
                    let data = storage.get_item(&key).ok()??;
                    let entry = serde_json::from_str::<Entry>(&data).ok()
                        .filter(|entry| entry.observed_at.is_finite() && entry.observed_at > 0.0);
                    if entry.is_none() { let _ = storage.remove_item(&key); }
                    entry
                })
            })
    }

    pub fn seed(&self, path: &str, at: f64) {
        let in_memory = self.memory.borrow().entries.iter().any(|(key, _)| key == path);
        if !in_memory {
            self.served(path, Some(at));
        }
    }

    /// Mark a cached response with its observation time, or clear the marker after a live read.
    pub fn served(&self, path: &str, at: Option<f64>) {
        if self.served.with_untracked(|items| items.get(path).copied()) != at {
            self.served.update(|items| match at {
                Some(at) => { items.insert(path.into(), at); }
                None => { items.remove(path); }
            });
        }
    }

    pub fn cached_at(&self, path: &str) -> Option<f64> {
        self.served.with(|items| items.get(path).copied())
    }
}

fn storage() -> impl Iterator<Item = web_sys::Storage> {
    web_sys::window().into_iter().flat_map(|window| [window.local_storage(), window.session_storage()])
        .filter_map(|storage| storage.ok().flatten())
}

fn persist(storage: &web_sys::Storage, key: &str, namespace: &str, json: &str) -> bool {
    if storage.set_item(key, json).is_ok() { return true; }
    let mut older = (0..storage.length().unwrap_or_default()).filter_map(|index| {
        let key = storage.key(index).ok()??;
        if !key.starts_with(namespace) { return None; }
        let body = storage.get_item(&key).ok()??;
        let entry: Entry = serde_json::from_str(&body).ok()?;
        Some((entry.observed_at, key))
    }).collect::<Vec<_>>();
    older.sort_by(|(a, _), (b, _)| a.total_cmp(b));
    for (_, old_key) in older {
        let _ = storage.remove_item(&old_key);
        if storage.set_item(key, json).is_ok() { return true; }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_persisted_read_requires_an_allowed_key_and_a_verified_scope() {
        let prefix = || "installation:read-cache:".to_owned();
        let allows = |path: &str| path == "/readings";
        let verified = ReadCache::new(prefix, || Some("session".to_owned()), allows);
        let memory_only = ReadCache::new(prefix, || None, allows);
        assert_eq!(verified.storage_key("/readings").as_deref(), Some("installation:read-cache:session:/readings"));
        assert_eq!(verified.storage_key("/sign-in"), None);
        assert_eq!(memory_only.storage_key("/readings"), None);
        verified.store("/sign-in", Entry { body: "private".into(), observed_at: 1.0 });
        assert!(verified.memory.borrow().entries.is_empty());
        assert!(verified.get("/sign-in").is_none());
        memory_only.store("/readings", Entry { body: "value".into(), observed_at: 2.0 });
        assert_eq!(memory_only.get("/readings").unwrap().body, "value");
        assert_eq!(memory_only.last_at("/readings"), Some(2.0));
    }

    #[test]
    fn replacing_a_read_releases_its_bytes_and_evicts_the_oldest_entry() {
        let entry = |body: &str| Entry { observed_at: 1.0, body: body.to_owned() };
        let mut memory = Memory::default();
        for index in 0..MAX_ENTRIES {
            memory.insert(&index.to_string(), entry("a"));
        }
        memory.insert("0", entry("ab"));
        memory.insert("new", entry("c"));
        assert_eq!(memory.entries.len(), MAX_ENTRIES);
        assert_eq!(memory.bytes, MAX_ENTRIES + 1);
        assert_eq!(memory.entries.front().unwrap().0, "2");
        assert_eq!(memory.entries[MAX_ENTRIES - 2].0, "0");
    }
}
