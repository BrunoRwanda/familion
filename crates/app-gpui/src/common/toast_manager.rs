//! Reactive toast queue state, auto-dismiss timers, and record builders for [`super::toast`].

use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{App, AppContext as _, ClickEvent, Context, Entity, SharedString, Task, Window};

/// Default visible lifetime (`10s`) before a toast automatically dismisses.
pub const TOAST_DURATION: Duration = Duration::from_secs(10);

/// Semantic status variant matching `ToastIcon` in `toast.tsx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastType {
    #[default]
    Default,
    Success,
    Info,
    Warning,
    Error,
    Loading,
}

/// Data model for a queued toast item inside [`ToastManager`].
#[derive(Clone)]
pub struct ToastRecord {
    pub id: u64,
    pub toast_type: ToastType,
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub duration: Option<Duration>,
    pub action_label: Option<SharedString>,
    pub on_action: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
}

impl ToastRecord {
    pub fn new(id: u64, title: impl Into<SharedString>) -> Self {
        Self {
            id,
            toast_type: ToastType::Default,
            title: title.into(),
            description: None,
            duration: Some(TOAST_DURATION),
            action_label: None,
            on_action: None,
        }
    }

    pub fn toast_type(mut self, toast_type: ToastType) -> Self {
        self.toast_type = toast_type;
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn duration(mut self, duration: Option<Duration>) -> Self {
        self.duration = duration;
        self
    }

    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action_label = Some(label.into());
        self.on_action = Some(Rc::new(handler));
        self
    }
}

/// Reactive GPUI state manager (`createToastManager` in `toast.tsx`).
#[derive(Default)]
pub struct ToastManager {
    next_id: u64,
    items: Vec<ToastRecord>,
    max_visible: usize,
    timers: HashMap<u64, Task<()>>,
}

impl ToastManager {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            items: Vec::new(),
            max_visible: 5,
            timers: HashMap::new(),
        }
    }

    pub fn max_visible(mut self, max_visible: usize) -> Self {
        self.max_visible = max_visible.max(1);
        self
    }

    pub fn toasts(&self) -> &[ToastRecord] {
        &self.items
    }

    pub fn push(&mut self, mut record: ToastRecord) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        record.id = id;
        self.items.push(record);
        if self.items.len() > self.max_visible.max(1) {
            let excess = self.items.len() - self.max_visible.max(1);
            for evicted in self.items.drain(0..excess) {
                self.timers.remove(&evicted.id);
            }
        }
        id
    }

    pub fn success(
        &mut self,
        title: impl Into<SharedString>,
        description: Option<SharedString>,
    ) -> u64 {
        let mut rec = ToastRecord::new(0, title).toast_type(ToastType::Success);
        rec.description = description;
        self.push(rec)
    }

    pub fn error(
        &mut self,
        title: impl Into<SharedString>,
        description: Option<SharedString>,
    ) -> u64 {
        let mut rec = ToastRecord::new(0, title).toast_type(ToastType::Error);
        rec.description = description;
        self.push(rec)
    }

    pub fn warning(
        &mut self,
        title: impl Into<SharedString>,
        description: Option<SharedString>,
    ) -> u64 {
        let mut rec = ToastRecord::new(0, title).toast_type(ToastType::Warning);
        rec.description = description;
        self.push(rec)
    }

    pub fn info(
        &mut self,
        title: impl Into<SharedString>,
        description: Option<SharedString>,
    ) -> u64 {
        let mut rec = ToastRecord::new(0, title).toast_type(ToastType::Info);
        rec.description = description;
        self.push(rec)
    }

    pub fn dismiss(&mut self, id: u64) {
        self.items.retain(|t| t.id != id);
        self.timers.remove(&id);
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.timers.clear();
    }

    pub fn has_unarmed_timers(&self) -> bool {
        self.items
            .iter()
            .any(|t| t.duration.is_some() && !self.timers.contains_key(&t.id))
    }

    /// Arms a background executor auto-dismiss timer for every active toast with a `duration`.
    pub fn arm_timers(&mut self, cx: &mut Context<Self>) {
        self.timers
            .retain(|id, _| self.items.iter().any(|t| t.id == *id));

        let pending: Vec<(u64, Duration)> = self
            .items
            .iter()
            .filter_map(|t| {
                let dur = t.duration?;
                (!self.timers.contains_key(&t.id)).then_some((t.id, dur))
            })
            .collect();

        for (id, duration) in pending {
            let task = cx.spawn(async move |this, cx| {
                cx.background_executor().timer(duration).await;
                let _ = this.update(cx, |m, cx| {
                    let before = m.items.len();
                    m.items.retain(|t| t.id != id);
                    if m.items.len() != before {
                        cx.notify();
                    }
                });
            });
            self.timers.insert(id, task);
        }
    }
}

/// Creates a GPUI [`Entity<ToastManager>`] (`createToastManager` in `toast.tsx`).
pub fn create_toast_manager(cx: &mut App) -> Entity<ToastManager> {
    cx.new(|_| ToastManager::new())
}
