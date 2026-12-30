use crate::packet::Packet;

pub struct NetworkNode {
    interfaces: Vec<Interface>,
    behaviour: Box<dyn DeviceBehaviour>,
}

pub trait DeviceBehaviour {
    fn process_packet(&mut self, packet: Packet);
}

enum Direction {
    Ingress,
    Egress,
    Bidirectional
}

struct Interface {
    direction: Direction
    enabled: bool
}