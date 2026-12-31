use std::collections::HashMap;
use std::rc::Rc;

use super::SharedInterface;
use super::SimObj;
use crate::device::interface;
use crate::frame::Frame;

struct Bridge {
    interfaces: Vec<SharedInterface>,
    forwarding_table: HashMap<u64, (String, u64)>,
    interface_id_map: HashMap<String, SharedInterface>,
    forwarding_expiry: u32
}

impl SimObj for Bridge {
    fn tick(&mut self, time: u64) {}
    fn reset(&mut self) {
        self.forwarding_table.clear();
    }
}

impl Bridge {
    pub fn new(&mut self, interfaces: Vec<SharedInterface>, forwarding_expiry: u32) -> Self {
        // first rust chain I'm proud of this :')
        let interface_id_map = interfaces.iter().map(|i| (i.borrow().id.clone(), Rc::clone(i))).collect();

        Self {
            interfaces,
            forwarding_table: HashMap::new(),
            interface_id_map,
            forwarding_expiry,
        }
    }

    pub fn process_frame(&mut self, frame: Frame, incoming_interface: String, time: u64) {
        let src_mac = frame.src_mac;
        let dest_mac = frame.dest_mac;
        self.forwarding_table.insert(src_mac, (incoming_interface, self.forwarding_expiry as u64 + time));

        if let Some((interface_id, expiry)) = self.forwarding_table.get(&dest_mac) && expiry >= &time {
            if let Some(interface) = self.interface_id_map.get(interface_id) {
                interface.borrow_mut().send(frame);
            }
        } else {
            for i in &self.interfaces {
                i.borrow_mut().send(frame.clone())
            }
        }
    }
}
