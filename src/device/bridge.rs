use super::interface::Interface;
use std::rc::Rc;
use std::cell::RefCell;

type SharedInterface = Rc<RefCell<Interface>>;

struct Bridge {
    interfaces: Vec<SharedInterface>,
}
