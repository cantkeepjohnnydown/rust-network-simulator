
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
        let mut interface = i.interface.borrow_mut();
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
        let mut interface = i.interface.borrow_mut();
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
        let mut interface = i.interface.borrow_mut();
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
        let mut interface = i.interface.borrow_mut();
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
        let mut interface = i.interface.borrow_mut();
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
        let mut interface = i.interface.borrow_mut();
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
        let mut interface = i.interface.borrow_mut();
        assert!(interface.pop_send_queue().is_none());
    }

    assert!(
        &bridge
            .forwarding_table
            .get(&[0x01, 0x00, 0x5E, 0x00, 0x53, 0xC7])
            .is_none()
    );
}
