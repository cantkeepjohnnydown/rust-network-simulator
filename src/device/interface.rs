use crate::{device::SimObj, frame::Frame};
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
        rx: VecDeque<Frame>,
    },
    Egress {
        tx: VecDeque<Frame>,
    },
    Bidirectional {
        rx: VecDeque<Frame>,
        tx: VecDeque<Frame>,
    },
}

impl SimObj for Interface {
    fn tick(&mut self, time: u64) {}
    fn reset(&mut self) {}
}

impl Interface {
    pub fn new(id: &str, throughput: u32, queue_max: u32, direction: Direction) -> Self {
        Self {
            id: String::from(id),
            throughput,
            queue_max,
            enabled: true,
            queues: match direction {
                Direction::In => Queues::Ingress {
                    rx: VecDeque::new(),
                },
                Direction::Out => Queues::Egress {
                    tx: VecDeque::new(),
                },
                Direction::Bi => Queues::Bidirectional {
                    rx: VecDeque::new(),
                    tx: VecDeque::new(),
                },
            },
        }
    }
    pub fn send(&mut self, frame: Frame) {
        if !self.enabled {
            return;
        }
        match &mut self.queues {
            Queues::Egress { tx } | Queues::Bidirectional { tx, .. } => {
                tx.push_back(frame);
            }
            Queues::Ingress { .. } => {}
        }
    }
    pub fn receive(&mut self, frame: Frame) {
        if !self.enabled {
            return;
        }
        match &mut self.queues {
            Queues::Ingress { rx } | Queues::Bidirectional { rx, .. } => {
                rx.push_back(frame);
            }
            Queues::Egress { .. } => {}
        }
    }
    pub fn pop_send_queue(&mut self) -> Option<Frame> {
        if !self.enabled {
            return None;
        }
        match &mut self.queues {
            Queues::Egress { tx } | Queues::Bidirectional { tx, .. } => tx.pop_front(),
            Queues::Ingress { .. } => None,
        }
    }
    pub fn pop_receive_queue(&mut self) -> Option<Frame> {
        if !self.enabled {
            return None;
        }
        match &mut self.queues {
            Queues::Ingress { rx } | Queues::Bidirectional { rx, .. } => rx.pop_front(),
            Queues::Egress { .. } => None,
        }
    }
    pub fn clear_send_queue(&mut self) {
        match &mut self.queues {
            Queues::Egress { tx } | Queues::Bidirectional { tx, .. } => tx.clear(),
            Queues::Ingress { .. } => {}
        }
    }
    pub fn clear_receive_queue(&mut self) {
        match &mut self.queues {
            Queues::Ingress { rx } | Queues::Bidirectional { rx, .. } => rx.clear(),
            Queues::Egress { .. } => {},
        }
    }
    pub fn disable(&mut self) {
        self.enabled = false;
        self.clear_send_queue();
        self.clear_receive_queue();

    }
    pub fn enabled(&mut self) {
        self.enabled = true;
    }
}
