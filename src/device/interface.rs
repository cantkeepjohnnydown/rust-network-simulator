use crate::{device::SimObj, packet::IpPacket};
use std::collections::VecDeque;

pub(super) struct Interface {
    pub id: String,
    enabled: bool,
    throughput: u32,
    queue_max: u32,
    queues: Queues,
}

pub enum Direction {
    In,
    Out,
    Bi,
}

enum Queues {
    Ingress {
        rx: VecDeque<IpPacket>,
    },
    Egress {
        tx: VecDeque<IpPacket>,
    },
    Bidirectional {
        rx: VecDeque<IpPacket>,
        tx: VecDeque<IpPacket>,
    },
}

impl SimObj for Interface {
    fn tick(&mut self, time: u64) {}
    fn reset(&mut self) {}
}

impl Interface {
    pub fn new(id: String, throughput: u32, queue_max: u32, direction: Direction) -> Self {
        Self {
            id,
            throughput,
            queue_max,
            enabled: true,
            queues: match direction {
                Direction::In =>
                    Queues::Ingress {
                        rx: VecDeque::new(),
                    },
                Direction::Out =>
                    Queues::Egress {
                        tx: VecDeque::new(),
                    },
                Direction::Bi =>
                    Queues::Bidirectional {
                        rx: VecDeque::new(),
                        tx: VecDeque::new(),
                    },
            },
        }
    }
    pub fn send(&mut self, packet: IpPacket, time: u64) {
        match &mut self.queues {
            Queues::Egress { tx } | Queues::Bidirectional { tx, .. } => {
                tx.push_back(packet);
            }
            Queues::Ingress { .. } => {}
        }
    }
    pub fn receive(&mut self, packet: IpPacket) {
        match &mut self.queues {
            Queues::Ingress { rx } | Queues::Bidirectional { rx, .. } => {
                rx.push_back(packet);
            }
            Queues::Egress { .. } => {}
        }
    }
    pub fn pop_send_queue(&mut self) -> Option<IpPacket> {
        match &mut self.queues {
            Queues::Egress { tx } | Queues::Bidirectional { tx, .. } => { tx.pop_front() }
            Queues::Ingress { .. } => { None }
        }
    }
    pub fn pop_receive_queue(&mut self) -> Option<IpPacket> {
        match &mut self.queues {
            Queues::Ingress { rx } | Queues::Bidirectional { rx, .. } => { rx.pop_front() }
            Queues::Egress { .. } => { None }
        }
    }
    pub fn clear_send_queue(&mut self) {
        match &mut self.queues {
            Queues::Egress { tx } | Queues::Bidirectional { tx, .. } => {
                tx.clear()
            }
            Queues::Ingress { .. } => {}
        }
    }
}
