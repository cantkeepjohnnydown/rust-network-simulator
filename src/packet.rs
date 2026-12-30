use crate::ip_protocol::IpProtocol;

pub struct Packet {
    send_ip: u32,
    receive_ip: u32,
    protocol: IpProtocol,
    data: String,
}