use super::SharedInterface;
use super::SimObj;

struct Bridge {
    interfaces: Vec<SharedInterface>,
}

impl SimObj for Bridge {
    fn tick(&mut self, time: u64) {}
    fn reset(&mut self) {}
}