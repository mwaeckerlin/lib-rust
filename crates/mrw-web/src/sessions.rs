use crate::secrets::random_token;
use std::collections::{HashMap, VecDeque};
use std::convert::Infallible;
use std::hash::Hash;
use std::num::NonZeroU32;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lookup<Revocation = Infallible> {
    Unknown,
    Expired,
    Revoked(Revocation),
}

struct Entry<T> {
    value: T,
    created: Instant,
    last: Instant,
}

impl<T> Entry<T> {
    fn expired(&self, now: Instant, idle: Option<Duration>, max_age: Option<Duration>) -> bool {
        idle.is_some_and(|limit| now.duration_since(self.last) > limit)
            || max_age.is_some_and(|limit| now.duration_since(self.created) > limit)
    }
}

struct State<T, R> {
    entries: HashMap<String, Entry<T>>,
    ended: HashMap<String, (Lookup<R>, Instant)>,
    idle: Option<Duration>,
    max_age: Option<Duration>,
}

pub struct MemorySessions<T, R = Infallible> {
    state: Mutex<State<T, R>>,
}

impl<T: Clone, R: Copy> MemorySessions<T, R> {
    pub fn new(idle: Option<Duration>, max_age: Option<Duration>) -> Self {
        Self { state: Mutex::new(State { entries: HashMap::new(), ended: HashMap::new(), idle, max_age }) }
    }

    pub fn set_timeouts(&self, idle: Option<Duration>, max_age: Option<Duration>) {
        let mut state = self.state.lock().expect("session lock");
        state.idle = idle;
        state.max_age = max_age;
    }

    pub fn create_with(&self, value: impl FnOnce(String, String) -> T) -> T {
        let now = Instant::now();
        let id = random_token();
        let value = value(id.clone(), random_token());
        let entry = Entry { value: value.clone(), created: now, last: now };
        self.state.lock().expect("session lock").entries.insert(id, entry);
        value
    }

    pub fn touch(&self, id: &str) -> Result<T, Lookup<R>> {
        self.lookup(id, true)
    }

    pub fn peek(&self, id: &str) -> Result<T, Lookup<R>> {
        self.lookup(id, false)
    }

    /// Returns the active values without counting the enumeration as session activity.
    pub fn active(&self) -> Vec<T> {
        let now = Instant::now();
        let state = self.state.lock().expect("session lock");
        state.entries.values()
            .filter(|entry| !entry.expired(now, state.idle, state.max_age))
            .map(|entry| entry.value.clone())
            .collect()
    }

    pub fn lookup(&self, id: &str, activity: bool) -> Result<T, Lookup<R>> {
        let now = Instant::now();
        let mut state = self.state.lock().expect("session lock");
        let State { entries, ended, idle, max_age } = &mut *state;
        let Some(entry) = entries.get_mut(id) else {
            return Err(ended.get(id).map_or(Lookup::Unknown, |(reason, _)| *reason));
        };
        if entry.expired(now, *idle, *max_age) {
            entries.remove(id);
            ended.insert(id.to_owned(), (Lookup::Expired, now));
            return Err(Lookup::Expired);
        }
        if activity { entry.last = now; }
        Ok(entry.value.clone())
    }

    pub fn remove(&self, id: &str) {
        self.state.lock().expect("session lock").entries.remove(id);
    }

    pub fn revoke(&self, id: &str, reason: R) {
        let mut state = self.state.lock().expect("session lock");
        if state.entries.remove(id).is_some() {
            state.ended.insert(id.to_owned(), (Lookup::Revoked(reason), Instant::now()));
        }
    }

    /// Retains only the reason and time after expiry or revocation, without the session value.
    pub fn sweep(&self) {
        let now = Instant::now();
        let mut state = self.state.lock().expect("session lock");
        let State { entries, ended, idle, max_age } = &mut *state;
        entries.retain(|id, entry| {
            if entry.expired(now, *idle, *max_age) {
                ended.insert(id.clone(), (Lookup::Expired, now));
                false
            } else {
                true
            }
        });
        if let Some(limit) = *max_age {
            ended.retain(|_, (_, at)| now.duration_since(*at) <= limit);
        }
    }

    pub fn count(&self) -> usize {
        self.state.lock().expect("session lock").entries.len()
    }
}

/// Counts all requests in a fixed-duration window starting with each key's first request.
pub struct FixedWindowRateLimit<K> {
    requests: HashMap<K, (Instant, usize)>,
    window: Duration,
}

impl<K: Eq + Hash> FixedWindowRateLimit<K> {
    pub fn new(window: Duration) -> Self {
        Self { requests: HashMap::new(), window }
    }

    pub fn attempt(&mut self, key: K, limit: usize) -> bool {
        let now = Instant::now();
        self.requests.retain(|_, (start, _)| now.duration_since(*start) < self.window);
        let (_, count) = self.requests.entry(key).or_insert((now, 0));
        *count += 1;
        *count <= limit
    }
}

pub struct RateLimit {
    attempts: Mutex<HashMap<String, VecDeque<Instant>>>,
    limit: NonZeroU32,
    window: Duration,
}

impl RateLimit {
    pub fn new(limit: NonZeroU32, window: Duration) -> Self {
        Self { attempts: Mutex::new(HashMap::new()), limit, window }
    }

    /// Counts one attempt. An error carries the seconds until another attempt is allowed.
    pub fn attempt(&self, client: &str) -> Result<(), u64> {
        let now = Instant::now();
        let mut attempts = self.attempts.lock().expect("rate limit lock");
        attempts.retain(|_, list| list.back().is_some_and(|last| now.duration_since(*last) < self.window));
        let list = attempts.entry(client.to_owned()).or_default();
        while list.front().is_some_and(|first| now.duration_since(*first) >= self.window) {
            list.pop_front();
        }
        if list.len() as u32 >= self.limit.get() {
            let first = *list.front().expect("a full list has a first entry");
            return Err((self.window - now.duration_since(first)).as_secs().max(1));
        }
        list.push_back(now);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peeking_does_not_renew_an_idle_session() {
        let sessions = MemorySessions::<_, ()>::new(None, None);
        let id = sessions.create_with(|id, _| id);
        let previous = Instant::now() - Duration::from_secs(60);
        sessions.state.lock().unwrap().entries.get_mut(&id).unwrap().last = previous;
        sessions.peek(&id).unwrap();
        assert_eq!(sessions.state.lock().unwrap().entries[&id].last, previous);
        sessions.touch(&id).unwrap();
        assert!(sessions.state.lock().unwrap().entries[&id].last > previous);
    }

    #[test]
    fn active_sessions_exclude_expired_and_revoked_values_without_renewing_the_rest() {
        let sessions = MemorySessions::<_, ()>::new(Some(Duration::from_secs(60)), None);
        let expired = sessions.create_with(|id, _| id);
        let revoked = sessions.create_with(|id, _| id);
        let active = sessions.create_with(|id, _| id);
        let now = Instant::now();
        let last_active = now - Duration::from_secs(10);
        {
            let mut state = sessions.state.lock().unwrap();
            state.entries.get_mut(&expired).unwrap().last = now - Duration::from_secs(70);
            state.entries.get_mut(&active).unwrap().last = last_active;
        }
        sessions.revoke(&revoked, ());
        assert_eq!(sessions.active(), vec![active.clone()]);
        assert_eq!(sessions.state.lock().unwrap().entries[&active].last, last_active);
    }
}
