//! The limiter: one budget per key (an account) and endpoint class (`send`, `read`, `admin`, ...).
//!
//! Pattern: Token bucket as a State object per key, with the clock handed in (a plain number of milliseconds, never read from the
//! system, so the rows run without waiting). A call that finds the bucket empty gets `NotYet { until }`, never an error that
//! retries itself in a loop. A penalty the service named (a `retry-after`) blocks the key until its time. The sheet comes from the
//! data of the package; a settings profile may only make a limit STRICTER (`LimitSheet::tightened`), never looser, and cannot add a
//! class. A class that is not on the sheet is refused (fail closed).

use std::collections::HashMap;
use std::hash::Hash;

/// One limit: `burst` calls at once, then one more every `every_ms` milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limit {
    burst: u32,
    every_ms: u64,
}

impl Limit {
    /// The limit, or `None` when the burst or the interval is zero (a limit that admits nothing or everything is no limit).
    #[must_use]
    pub fn new(burst: u32, every_ms: u64) -> Option<Self> {
        (burst > 0 && every_ms > 0).then_some(Self { burst, every_ms })
    }

    /// The burst.
    #[must_use]
    pub fn burst(self) -> u32 {
        self.burst
    }

    /// The milliseconds between two calls once the burst is used.
    #[must_use]
    pub fn every_ms(self) -> u64 {
        self.every_ms
    }

    /// The stricter of two limits: the smaller burst and the longer interval.
    #[must_use]
    pub fn stricter_of(self, other: Self) -> Self {
        Self {
            burst: self.burst.min(other.burst),
            every_ms: self.every_ms.max(other.every_ms),
        }
    }
}

/// Pattern: Value Object - the limits of one service by endpoint class.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LimitSheet {
    classes: HashMap<String, Limit>,
}

impl LimitSheet {
    /// The sheet of `classes`; a class named twice keeps the stricter limit.
    #[must_use]
    pub fn new(classes: Vec<(String, Limit)>) -> Self {
        let mut sheet = HashMap::new();
        for (class, limit) in classes {
            sheet
                .entry(class)
                .and_modify(|have: &mut Limit| *have = have.stricter_of(limit))
                .or_insert(limit);
        }
        Self { classes: sheet }
    }

    /// The limit of `class`.
    #[must_use]
    pub fn get(&self, class: &str) -> Option<Limit> {
        self.classes.get(class).copied()
    }

    /// This sheet tightened by a settings profile: a class of the profile that is on this sheet takes the stricter limit; a class
    /// the profile names and this sheet does not is ignored (a profile cannot add a class); a class only on this sheet stays.
    #[must_use]
    pub fn tightened(&self, profile: &Self) -> Self {
        let classes = self
            .classes
            .iter()
            .map(|(class, limit)| {
                let limit = profile
                    .classes
                    .get(class)
                    .map_or(*limit, |asked| limit.stricter_of(*asked));
                (class.clone(), limit)
            })
            .collect();
        Self { classes }
    }
}

/// The answer to one `admit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admit {
    /// The call may go out now.
    Go,
    /// Not before this moment (milliseconds on the same clock).
    NotYet {
        /// The earliest moment a call may be tried again.
        until: u64,
    },
    /// The class is not on the sheet: refused.
    NoSuchClass,
}

#[derive(Debug)]
struct Bucket {
    tokens: u32,
    last: u64,
    blocked_until: u64,
}

/// Pattern: State - the buckets of all keys over one sheet.
#[derive(Debug)]
pub struct Limiter<K> {
    sheet: LimitSheet,
    buckets: HashMap<(K, String), Bucket>,
}

impl<K: Eq + Hash + Clone> Limiter<K> {
    /// A limiter over `sheet`.
    #[must_use]
    pub fn new(sheet: LimitSheet) -> Self {
        Self {
            sheet,
            buckets: HashMap::new(),
        }
    }

    /// Asks to send one call for `key` in `class` at `now` (milliseconds). A `Go` uses one token.
    pub fn admit(&mut self, key: &K, class: &str, now: u64) -> Admit {
        let Some(limit) = self.sheet.get(class) else {
            return Admit::NoSuchClass;
        };
        let bucket = self.bucket(key, class, limit, now);
        if now < bucket.blocked_until {
            return Admit::NotYet {
                until: bucket.blocked_until,
            };
        }
        let gained = now.saturating_sub(bucket.last) / limit.every_ms;
        if gained > 0 {
            let more = u32::try_from(gained.min(u64::from(limit.burst))).unwrap_or(limit.burst);
            bucket.tokens = bucket.tokens.saturating_add(more).min(limit.burst);
            bucket.last = bucket.last.saturating_add(gained * limit.every_ms);
        }
        if bucket.tokens == limit.burst {
            // a full bucket stores no time credit: the next refill counts from this call
            bucket.last = now;
        }
        if bucket.tokens == 0 {
            return Admit::NotYet {
                until: bucket.last.saturating_add(limit.every_ms),
            };
        }
        bucket.tokens -= 1;
        Admit::Go
    }

    /// The service named a penalty for `key` in `class`: no call before `until`. A shorter penalty never shortens a longer one.
    pub fn penalise(&mut self, key: &K, class: &str, until: u64) {
        let Some(limit) = self.sheet.get(class) else {
            return;
        };
        let bucket = self.bucket(key, class, limit, 0);
        bucket.blocked_until = bucket.blocked_until.max(until);
    }

    fn bucket(&mut self, key: &K, class: &str, limit: Limit, now: u64) -> &mut Bucket {
        self.buckets
            .entry((key.clone(), class.to_owned()))
            .or_insert(Bucket {
                tokens: limit.burst,
                last: now,
                blocked_until: 0,
            })
    }
}
