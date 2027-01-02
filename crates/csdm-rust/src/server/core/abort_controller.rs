// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/abort-controller.ts

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

type AbortListener = Box<dyn FnOnce() + Send>;

/// Cooperative cancellation signal equivalent to Web/Node `AbortSignal`.
#[derive(Clone, Default)]
pub struct AbortSignal {
    aborted: Arc<AtomicBool>,
    listeners: Arc<Mutex<Vec<AbortListener>>>,
}

impl std::fmt::Debug for AbortSignal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AbortSignal")
            .field("aborted", &self.is_aborted())
            .finish()
    }
}

impl AbortSignal {
    pub fn is_aborted(&self) -> bool {
        self.aborted.load(Ordering::SeqCst)
    }

    /// Registers a one-shot callback invoked when aborted. If already aborted, invokes immediately.
    pub fn on_abort<F>(&self, callback: F)
    where
        F: FnOnce() + Send + 'static,
    {
        if self.is_aborted() {
            callback();
            return;
        }
        if let Ok(mut listeners) = self.listeners.lock() {
            if self.is_aborted() {
                drop(listeners);
                callback();
            } else {
                listeners.push(Box::new(callback));
            }
        }
    }
}

/// Cooperative cancellation controller equivalent to Web/Node `AbortController`.
#[derive(Clone, Default, Debug)]
pub struct AbortController {
    signal: AbortSignal,
}

impl AbortController {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn signal(&self) -> AbortSignal {
        self.signal.clone()
    }

    pub fn is_aborted(&self) -> bool {
        self.signal.is_aborted()
    }

    pub fn abort(&self) {
        let was_aborted = self.signal.aborted.swap(true, Ordering::SeqCst);
        if was_aborted {
            return;
        }
        if let Ok(mut listeners) = self.signal.listeners.lock() {
            let drained: Vec<_> = listeners.drain(..).collect();
            drop(listeners);
            for cb in drained {
                cb();
            }
        }
    }
}

/// Stateful registry managing the single active renderer abort controller.
#[derive(Default)]
pub struct RendererAbortControllerStore {
    current: Mutex<Option<AbortController>>,
}

impl RendererAbortControllerStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Aborts any previous renderer controller and installs a fresh one.
    pub fn create(&self) -> AbortController {
        let mut guard = self.current.lock().expect("renderer abort lock poisoned");
        if let Some(prev) = guard.take() {
            prev.abort();
        }
        let next = AbortController::new();
        *guard = Some(next.clone());
        next
    }

    /// Aborts and clears the current renderer controller, if any.
    pub fn abort(&self) {
        let mut guard = self.current.lock().expect("renderer abort lock poisoned");
        if let Some(prev) = guard.take() {
            prev.abort();
        }
    }

    pub fn has_active(&self) -> bool {
        self.current
            .lock()
            .map(|guard| guard.is_some())
            .unwrap_or(false)
    }
}

static RENDERER_ABORT_STORE: OnceLock<RendererAbortControllerStore> = OnceLock::new();

fn global_store() -> &'static RendererAbortControllerStore {
    RENDERER_ABORT_STORE.get_or_init(RendererAbortControllerStore::new)
}

/// Mirrors `createRendererAbortController()` in `abort-controller.ts`.
pub fn create_renderer_abort_controller() -> AbortController {
    global_store().create()
}

/// Mirrors `abortRendererController()` in `abort-controller.ts`.
pub fn abort_renderer_controller() {
    global_store().abort();
}
