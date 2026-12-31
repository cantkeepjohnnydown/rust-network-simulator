use crate::packet::IpPacket;

#[derive(Clone)]
pub struct Frame {
    pub src_mac: u64,
    pub dest_mac: u64,
    payload: IpPacket,
}
