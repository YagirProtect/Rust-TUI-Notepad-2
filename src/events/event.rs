#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SubscriptionId(u64);

type Handler<T> = Box<dyn FnMut(&T)>;

pub struct Event<T> {
    handlers: Vec<(SubscriptionId, Handler<T>)>,
    next_id: u64,
}

impl<T> Event<T> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            handlers: Vec::new(),
            next_id: 0,
        }
    }

    pub fn add(&mut self, handler: impl FnMut(&T) + 'static) -> SubscriptionId {
        let id = SubscriptionId(self.next_id);
        self.next_id += 1;

        self.handlers.push((id, Box::new(handler)));
        id
    }

    pub fn remove(&mut self, id: SubscriptionId) {
        self.handlers.retain(|(handler_id, _)| *handler_id != id);
    }

    pub fn fire(&mut self, data: &T) {
        for (_, handler) in &mut self.handlers {
            handler(data);
        }
    }
}

impl<T> Default for Event<T> {
    fn default() -> Self {
        Self::new()
    }
}
