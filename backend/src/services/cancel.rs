// -*- coding: utf-8 -*-
//! Cancellation registry for running tasks.
//!
//! Each task execution registers an `Arc<AtomicBool>` cancel flag here.
//! The cancel handler flips the flag; the Rhai `on_progress` callback
//! checks it every N operations and aborts the script when set.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use uuid::Uuid;

pub type CancelFlag = Arc<AtomicBool>;

/// Thread-safe registry mapping running task IDs to their cancel flags.
#[derive(Clone, Default)]
pub struct CancellationRegistry(Arc<Mutex<HashMap<Uuid, CancelFlag>>>);

impl CancellationRegistry {
    pub fn new() -> Self {
        Self(Arc::new(Mutex::new(HashMap::new())))
    }

    /// Register a new cancel flag for a task and return it.
    pub fn register(&self, task_id: Uuid) -> CancelFlag {
        let flag = Arc::new(AtomicBool::new(false));
        if let Ok(mut map) = self.0.lock() {
            map.insert(task_id, flag.clone());
        }
        flag
    }

    /// Signal cancellation. Returns true if the task was found.
    pub fn cancel(&self, task_id: &Uuid) -> bool {
        if let Ok(map) = self.0.lock() {
            if let Some(flag) = map.get(task_id) {
                flag.store(true, Ordering::Relaxed);
                return true;
            }
        }
        false
    }

    /// Remove a task's cancel flag after execution finishes.
    pub fn unregister(&self, task_id: &Uuid) {
        if let Ok(mut map) = self.0.lock() {
            map.remove(task_id);
        }
    }

    pub fn is_cancelled(&self, task_id: &Uuid) -> bool {
        if let Ok(map) = self.0.lock() {
            if let Some(flag) = map.get(task_id) {
                return flag.load(Ordering::Relaxed);
            }
        }
        false
    }
}
