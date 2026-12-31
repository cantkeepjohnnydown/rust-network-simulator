use crate::ip_protocol::IpProtocol;

pub struct IpPacket {
    pub src_ip: u32,
    pub dest_ip: u32,
    protocol: IpProtocol,
    data: String,
}