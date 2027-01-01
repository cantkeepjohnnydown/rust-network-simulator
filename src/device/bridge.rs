use std::collections::HashMap;
use std::rc::Rc;

use super::SharedInterface;
use super::SimObj;
use crate::frame::Frame;

struct Bridge {
    interfaces: Vec<SharedInterface>,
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
            interfaces,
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
                let mut interface = i.borrow_mut();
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
mod tests {
    use super::*;
    use crate::{
        device::{interface::Direction, new_interface},
        packet::IpPacket,
        packet::IpProtocol,
    };

    #[test]
    fn stores_and_overwrites_route() {
        let mut bridge = Bridge::new(
            vec![
                new_interface(String::from("bridge1-xe-0/0/1"), 1000, 1000, Direction::Bi),
                new_interface(String::from("bridge1-xe-0/0/2"), 1000, 1000, Direction::Bi),
            ],
            5000,
        );
        let packet = IpPacket::new(
            [192, 0, 2, 1],
            [192, 0, 2, 2],
            IpProtocol::Udp,
            String::from("hello!"),
        );
        bridge.process_frame(
            Frame::new(
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0x19],
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0xC7],
                packet.clone(),
            ),
            String::from("bridge1-xe-0/0/1"),
            1,
        );
        bridge.process_frame(
            Frame::new(
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0xC7],
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0x19],
                packet.clone(),
            ),
            String::from("bridge1-xe-0/0/2"),
            2,
        );
        bridge.process_frame(
            Frame::new(
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0xDD],
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0x19],
                packet.clone(),
            ),
            String::from("bridge1-xe-0/0/2"),
            5,
        );
        let active_addresses = bridge.get_active_addresses(3);
        assert_eq!(
            *active_addresses
                .get(&String::from("bridge1-xe-0/0/1"))
                .unwrap(),
            vec![[0x00, 0x00, 0x5E, 0x00, 0x53, 0x19]]
        );
        assert_eq!(
            *active_addresses
                .get(&String::from("bridge1-xe-0/0/2"))
                .unwrap(),
            vec![
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0xC7],
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0xDD]
            ]
        );
        bridge.process_frame(
            Frame::new(
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0xDD],
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0x19],
                packet.clone(),
            ),
            String::from("bridge1-xe-0/0/1"),
            5,
        );
        let active_addresses_after = bridge.get_active_addresses(10);
        assert_eq!(
            *active_addresses_after
                .get(&String::from("bridge1-xe-0/0/1"))
                .unwrap(),
            vec![
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0x19],
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0xDD]
            ]
        );
        assert_eq!(
            *active_addresses_after
                .get(&String::from("bridge1-xe-0/0/2"))
                .unwrap(),
            vec![[0x00, 0x00, 0x5E, 0x00, 0x53, 0xC7]]
        );
    }

    #[test]
    fn mac_address_routes_or_floods() {
        let mut bridge = Bridge::new(
            vec![
                new_interface(String::from("bridge1-xe-0/0/1"), 1000, 1000, Direction::Bi),
                new_interface(String::from("bridge1-xe-0/0/2"), 1000, 1000, Direction::Bi),
                new_interface(String::from("bridge1-xe-0/0/3"), 1000, 1000, Direction::Bi),
            ],
            5000,
        );
        let packet = IpPacket::new(
            [192, 0, 2, 1],
            [192, 0, 2, 2],
            IpProtocol::Udp,
            String::from("hello!"),
        );
        bridge.process_frame(
            Frame::new(
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0x19],
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0xC7],
                packet.clone(),
            ),
            String::from("bridge1-xe-0/0/1"),
            1,
        );

        for i in &bridge.interfaces {
            let mut interface = i.borrow_mut();
            if interface.id == String::from("bridge1-xe-0/0/1") {
                assert!(interface.pop_send_queue().is_none());
            } else {
                assert!(interface.pop_send_queue().is_some());
            }
        }

        bridge.process_frame(
            Frame::new(
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0xC7],
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0x19],
                packet.clone(),
            ),
            String::from("bridge1-xe-0/0/2"),
            2,
        );

        for i in &bridge.interfaces {
            let mut interface = i.borrow_mut();
            if interface.id == String::from("bridge1-xe-0/0/1") {
                assert!(interface.pop_send_queue().is_some());
            } else {
                assert!(interface.pop_send_queue().is_none());
            }
        }
    }

    #[test]
    fn filters_same_interface_out() {
        let mut bridge = Bridge::new(
            vec![
                new_interface(String::from("bridge1-xe-0/0/1"), 1000, 1000, Direction::Bi),
                new_interface(String::from("bridge1-xe-0/0/2"), 1000, 1000, Direction::Bi),
            ],
            5000,
        );
        let packet = IpPacket::new(
            [192, 0, 2, 1],
            [192, 0, 2, 2],
            IpProtocol::Udp,
            String::from("hello!"),
        );
        bridge.process_frame(
            Frame::new(
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0x19],
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0xC7],
                packet.clone(),
            ),
            String::from("bridge1-xe-0/0/1"),
            1,
        );

        for i in &bridge.interfaces {
            let mut interface = i.borrow_mut();
            if interface.id == String::from("bridge1-xe-0/0/1") {
                assert!(interface.pop_send_queue().is_none());
            } else {
                assert!(interface.pop_send_queue().is_some());
            }
        }

        bridge.process_frame(
            Frame::new(
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0xC7],
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0x19],
                packet.clone(),
            ),
            String::from("bridge1-xe-0/0/1"),
            1,
        );

        for i in &bridge.interfaces {
            let mut interface = i.borrow_mut();
            assert!(interface.pop_send_queue().is_none());
        }
    }


    #[test]
    fn multicast_floods_dest_ignores_source() {
        let mut bridge = Bridge::new(
            vec![
                new_interface(String::from("bridge1-xe-0/0/1"), 1000, 1000, Direction::Bi),
                new_interface(String::from("bridge1-xe-0/0/2"), 1000, 1000, Direction::Bi),
                new_interface(String::from("bridge1-xe-0/0/3"), 1000, 1000, Direction::Bi),
            ],
            5000,
        );
        let packet = IpPacket::new(
            [192, 0, 2, 1],
            [192, 0, 2, 2],
            IpProtocol::Udp,
            String::from("hello!"),
        );
        bridge.process_frame(
            Frame::new(
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0x19],
                [0x01, 0x00, 0x5E, 0x00, 0x53, 0xC7],
                packet.clone(),
            ),
            String::from("bridge1-xe-0/0/1"),
            1,
        );

        for i in &bridge.interfaces {
            let mut interface = i.borrow_mut();
            if interface.id == String::from("bridge1-xe-0/0/1") {
                assert!(interface.pop_send_queue().is_none());
            } else {
                assert!(interface.pop_send_queue().is_some());
            }
        }

        bridge.process_frame(
            Frame::new(
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0xC7],
                [0x01, 0x00, 0x5E, 0x00, 0x53, 0x19],
                packet.clone(),
            ),
            String::from("bridge1-xe-0/0/2"),
            2,
        );

        for i in &bridge.interfaces {
            let mut interface = i.borrow_mut();
            if interface.id == String::from("bridge1-xe-0/0/2") {
                assert!(interface.pop_send_queue().is_none());
            } else {
                assert!(interface.pop_send_queue().is_some());
            }
        }

        bridge.process_frame(
            Frame::new(
                [0x01, 0x00, 0x5E, 0x00, 0x53, 0xC7],
                [0x00, 0x00, 0x5E, 0x00, 0x53, 0x19],
                packet.clone(),
            ),
            String::from("bridge1-xe-0/0/2"),
            3,
        );

        for i in &bridge.interfaces {
            let mut interface = i.borrow_mut();
            assert!(interface.pop_send_queue().is_none());
        }
        
        assert!(&bridge.forwarding_table.get(&[0x01, 0x00, 0x5E, 0x00, 0x53, 0xC7]).is_none());
    }
}
