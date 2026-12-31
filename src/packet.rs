#[derive(Clone)]
pub struct IpPacket {
    pub src_ip: u32,
    pub dest_ip: u32,
    protocol: IpProtocol,
    data: String,
}

// everything with the concept of an IP protocol probably needs the packet too
#[derive(Clone)]
pub enum IpProtocol {
    Udp,
    Tcp,
    Icmp,
    Ospf,
}