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

pub fn new_interface(id: String, throughput: u32, queue_max: u32, direction: interface::Direction) -> SharedInterface {
    Rc::new(RefCell::new(interface::Interface::new(id, throughput, queue_max, direction)))
}