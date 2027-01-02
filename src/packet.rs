#[derive(Clone)]
pub struct IpPacket {
    pub src_ip: [u8; 4],
    pub dest_ip: [u8; 4],
    protocol: IpProtocol,
    data: String,
}

pub struct Ipv6Packet {
    pub src_ip: [u8; 16],
    pub dest_ip: [u8; 16],
    protocol: IpProtocol,
    data: String,
}

impl IpPacket {
    pub fn new(src_ip: [u8; 4], dest_ip: [u8; 4], protocol: IpProtocol, data: String) -> IpPacket {
        Self {
            src_ip,
            dest_ip,
            protocol,
            data,
        }
    }
}

// everything with the concept of an IP protocol probably needs the packet too
#[derive(Clone)]
pub enum IpProtocol {
    Udp,
    Tcp,
    Icmp,
    Ospf,
}
