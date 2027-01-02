use std::collections::HashMap;
use std::rc::Rc;

use super::SharedInterface;
use super::SimObj;
use crate::frame::Frame;

struct AccessInterface {
    interface: SharedInterface,
    vlan: u16,
}

struct Bridge {
    interfaces: Vec<AccessInterface>,
    forwarding_table: HashMap<[u8; 6], (String, u64)>,
    interface_id_map: HashMap<String, SharedInterface>,
    forwarding_expiry: u32,
}

impl SimObj for Bridge {
    fn tick(&mut self, time: u64) {}
    fn reset(&mut self) {
        self.forwarding_table.clear();
    }
}

impl Bridge {
    pub fn new(interfaces: Vec<SharedInterface>, forwarding_expiry: u32) -> Self {
        // first rust chain I'm proud of this :')
        let interface_id_map = interfaces
            .iter()
            .map(|i| (i.borrow().id.clone(), Rc::clone(i)))
            .collect();

        // needs error checking on duplicate interface IDs.

        Self {
            interfaces: interfaces
                .iter()
                .map(|interface| AccessInterface {
                    interface: interface.clone(),
                    vlan: 4095,
                })
                .collect(),
            forwarding_table: HashMap::new(),
            interface_id_map,
            forwarding_expiry,
        }
    }

    pub fn process_frame(&mut self, frame: Frame, incoming_interface: String, time: u64) {
        let src_mac = frame.src_mac;
        let dest_mac = frame.dest_mac;

        if src_mac[0] & 1 == 1 {
            // ignore frame from incoming multicast address
            // don't learn in forwarding table
            return;
        }

        self.forwarding_table.insert(
            src_mac,
            (
                incoming_interface.clone(),
                self.forwarding_expiry as u64 + time,
            ),
        );

        if let Some((interface_id, expiry)) = self.forwarding_table.get(&dest_mac)
            // ignore expired entry
            && expiry >= &time
        {
            if let Some(interface) = self.interface_id_map.get(interface_id)
                && interface_id != &incoming_interface
            {
                interface.borrow_mut().send(frame);
            }
        } else {
            for i in &self.interfaces {
                let mut interface = i.interface.borrow_mut();
                if interface.id != incoming_interface {
                    interface.send(frame.clone())
                }
            }
        }
    }

    pub fn get_active_addresses(&self, time: u64) -> HashMap<String, Vec<[u8; 6]>> {
        let mut active_address: HashMap<String, Vec<[u8; 6]>> = HashMap::new();
        for (mac, (id, expiry)) in self.forwarding_table.iter() {
            if expiry >= &time {
                active_address.entry(id.clone()).or_default().push(*mac);
            }
        }
        active_address
            .iter()
            .map(|(id, macs)| {
                let mut sorted = macs.clone();
                sorted.sort();
                (id.clone(), sorted)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;