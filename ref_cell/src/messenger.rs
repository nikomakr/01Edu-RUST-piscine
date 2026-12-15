use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub struct Tracker {
    pub messages: RefCell<Vec<String>>,
    pub value: Cell<usize>,
    pub max: usize,
}

impl Tracker {
    pub fn new(max: usize) -> Self {
        Tracker {
            messages: RefCell::new(Vec::new()),
            value: Cell::new(0),
            max,
        }
    }

    pub fn set_value<T>(&self, value: &Rc<T>) {
        let count = Rc::strong_count(value);
        if count > self.max {
            self.messages
                .borrow_mut()
                .push("Error: You can't go over your quota!".to_string());
            return;
        }
        self.value.set(count);
        let percent = count * 100 / self.max;
        if percent > 70 {
            self.messages.borrow_mut().push(format!(
                "Warning: You have used up over {}% of your quota!",
                percent
            ));
        }
    }

    pub fn peek<T>(&self, value: &Rc<T>) {
        let percent = Rc::strong_count(value) * 100 / self.max;
        self.messages.borrow_mut().push(format!(
            "Info: This value would use {}% of your quota",
            percent
        ));
    }
}
