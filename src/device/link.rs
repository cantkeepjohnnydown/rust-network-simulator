use super::interface::Interface;
use std::rc::Rc;
use std::cell::RefCell;

type SharedInterface = Rc<RefCell<Interface>>;

pub(super) struct Link {
    throughput: u32,
    interface_a: Option<SharedInterface>,
    interface_b: Option<SharedInterface>,
}

impl Link {}
