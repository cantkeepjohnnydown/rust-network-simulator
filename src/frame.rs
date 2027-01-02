use crate::packet::IpPacket;

#[derive(Clone)]
pub struct Frame {
    pub src_mac: [u8; 6],
    pub dest_mac: [u8; 6],
    payload: IpPacket,
}

impl Frame {
    pub fn new(src_mac: [u8; 6], dest_mac: [u8; 6], payload: IpPacket) -> Frame {
        Self {
            src_mac,
            dest_mac,
            payload,
        }
    }
}
