use super::SharedInterface;
use super::SimObj;
use crate::frame::Frame;
use std::collections::VecDeque;
use std::rc::Rc;

pub struct Link {
    throughput: u32,
    interface_a: Option<SharedInterface>,
    interface_b: Option<SharedInterface>,
    inflight_queue: VecDeque<(u64, Frame, SharedInterface)>, // (arrival_time, frame, sending_interface)
    delay: u64,
}

impl SimObj for Link {
    fn tick(&mut self, time: u64) {
        // check each interface for frames to send
        for (sender, receiver) in [
            (&self.interface_a, &self.interface_b),
            (&self.interface_b, &self.interface_a),
        ] {
            if let Some(sender) = sender {
                if let Some(receiver) = receiver {
                    if let Some(frame) = sender.borrow_mut().pop_send_queue() {
                        self.inflight_queue.push_back((
                            time + self.delay,
                            frame,
                            Rc::clone(receiver),
                        ));
                    }
                } else {
                    // No connection on other end, so clear sender
                    sender.borrow_mut().clear_send_queue();
                }
            }
        }
        // TODO: Pop through inflight queue for frames in flight and send them to interfaces.
    }
    fn reset(&mut self) {
        self.inflight_queue.clear();
    }
}
