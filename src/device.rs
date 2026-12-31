use std::rc::Rc;
use std::cell::RefCell;

mod interface;
pub mod link;
pub mod bridge;

pub trait SimObj {
    fn tick(&mut self, time: u64);
    fn reset(&mut self);
}

type SharedInterface = Rc<RefCell<interface::Interface>>;