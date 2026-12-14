use std::fmt::format;

use crate::packet::OperacionArp::self;
use crate::packet::Paquete;
use crate::packet::PaqueteArp;
use crate::packet::PaqueteEthernet;
use crate::packet::PaqueteIpv4;
use crate::packet::PaqueteUdp;
use crate::packet::PaqueteIcmp;
use crate::packet::PaqueteTcp; 
use crate::packet::TipoPaquete;

pub enum ElementosCabecera {
    Titulo(usize), //titulo de la cabecera x seleccionada
    Campos(usize, usize), // campos x de la cabecera y seleccionada
}

#[derive(PartialEq)]
pub struct Cabecera {
    pub titulo : String,
    pub campos : Vec<String>,
    pub desplegada : bool,
}

impl Cabecera {
    fn construir_campos_cabecera_frame(paquete: &Paquete) -> Vec<String> {
        let mut campos_cabecera_frame: Vec<String> = Vec::new();
        campos_cabecera_frame.push(format!("Encapsulation type: {}", paquete.datalink));
        campos_cabecera_frame.push(format!("Frame Number: {}", paquete.num));
        campos_cabecera_frame.push(format!("Frame Length: {} bytes, {} bits", paquete.length, paquete.length*8));
        campos_cabecera_frame.push(format!("[Coloring rule String : {}]", paquete.protocol));
        return campos_cabecera_frame;
    }
    fn construir_cabecera_frame(paquete: &Paquete) -> Cabecera {
        let titulo_cabecera_frame: String = format!("Frame {}: Packet, {} bytes on wire ({} bits), {} bytes captured ({} bits)", paquete.num, paquete.length, paquete.length*8, paquete.length, paquete.length*8);
        let campos: Vec<String> = Self::construir_campos_cabecera_frame(paquete);
        Cabecera {
            titulo : titulo_cabecera_frame,
            campos : campos,
            desplegada : false,
        }
    }

    fn construir_campos_cabecera_ethernet(paquete: &Paquete) -> Vec<String> {
        let mut campos_cabecera_ethernet: Vec<String> = Vec::new();
        campos_cabecera_ethernet.push(format!("Destination: {}", paquete.ethernet.destination));
        campos_cabecera_ethernet.push(format!("Source: {}", paquete.ethernet.source));
        campos_cabecera_ethernet.push(format!("Type: {:#06x}", paquete.ethernet.tipo));
        return campos_cabecera_ethernet;
    }

    fn construir_cabecera_ethernet(paquete: &Paquete) -> Cabecera {
        let titulo_cabecera_ethernet : String = format!("Ethernet II, Src: {} ({}), Dst: {} ({})", paquete.source, paquete.source, paquete.destination, paquete.destination);
        let campos : Vec<String> = Self::construir_campos_cabecera_ethernet(paquete);
        Cabecera {
            titulo : titulo_cabecera_ethernet,
            campos : campos,
            desplegada : false,
        }
    }

    fn construir_campos_cabecera_arp(paquete: &PaqueteArp) -> Vec<String>{
        let mut campos_cabecera_arp: Vec<String> = Vec::new();
        campos_cabecera_arp.push(format!("Sender MAC address: {}", paquete.sender_mac));
        campos_cabecera_arp.push(format!("Sender IP address: {}", paquete.sender_ip));
        campos_cabecera_arp.push(format!("Target MAC address: {}", paquete.target_mac));
        campos_cabecera_arp.push(format!("Target IP address: {}", paquete.target_ip));
        return campos_cabecera_arp;
    }

    fn construir_cabecera_arp(paquete: &PaqueteArp) -> Cabecera{
        let titulo_cabecera_arp : String = match paquete.operacion {
            OperacionArp::Desconocido => format!("Address Resolution Protocol (unknown)"),
            OperacionArp::Reply => format!("Address Resolution Protocol (reply)"),
            OperacionArp::Request => format!("Address Resolution Protocol (request)"),
        };
        let campos : Vec<String> = Self::construir_campos_cabecera_arp(paquete);
        Cabecera {
            titulo : titulo_cabecera_arp,
            campos : campos,
            desplegada : false,
        }
    }

    fn construir_campos_cabecera_ipv4(paquete: &Paquete) -> Vec <String> {
        let mut campos_cabecera_ipv4: Vec<String> = Vec::new();
        campos_cabecera_ipv4.push(format!("Protocol: {}", paquete.protocol));
        campos_cabecera_ipv4.push(format!("Source Address: {}",paquete.source));
        campos_cabecera_ipv4.push(format!("Source Destination: {}",paquete.destination));
        return campos_cabecera_ipv4;
    }

    fn construir_cabecera_ipv4(paquete: &Paquete) -> Cabecera {
        let titulo_cabecera_ipv4 : String = format!("Internet Protocol Version 4, Src: {}, Dst: {}", paquete.source, paquete.destination);
        let campos : Vec<String> = Self::construir_campos_cabecera_ipv4(paquete);
        Cabecera {
            titulo : titulo_cabecera_ipv4,
            campos : campos,
            desplegada : false,
        }
    }

    fn construir_campos_cabecera_icmp(paquete: &PaqueteIcmp) -> Vec<String> {
        let mut campos_cabecera_icmp: Vec<String> = Vec::new();
        let tipo_icmp: &str = match paquete.icmp_type {
            0 => "Echo Reply (0)",
            3 => "Destination Unreachable (3)",
            4 => "Source Quench (4)",
            5 => "Redirect (5)",
            8 => "Echo Request (8)",
            9 => "Router Advertisement (9)",
            10 => "Router Solicitation (10)",
            11 => "Time Exceeded (11)",
            12 => "Parameter Problem (12)",
            13 => "Timestamp Request (13)",
            14 => "Timestamp Reply (14)",
            _ => "Unknown",
        };
        campos_cabecera_icmp.push(format!("Type: {}", tipo_icmp));
        campos_cabecera_icmp.push(format!("Code: {}", paquete.icmp_code));
        return campos_cabecera_icmp;
    }

    fn construir_cabecera_icmp(paquete: &PaqueteIcmp) -> Cabecera {
        let titulo_cabecera_icmp : String = format!("Internet Control Message Protocol");
        let campos : Vec<String> = Self::construir_campos_cabecera_icmp(paquete);
        Cabecera {
            titulo : titulo_cabecera_icmp,
            campos : campos,
            desplegada : false,
        }
    }

    pub fn construir_titulo_tcp(paquete_tcp: &PaqueteTcp) -> String{ // funcion muy tonta, pero es necesaria para escalarla despues
        format!("Transmission Control Protocol, Src Port: {}, Dst Port {}, {:?}", paquete_tcp.source_port, paquete_tcp.destination_port, paquete_tcp.flags)
    }

    fn construir_campos_cabecera_tcp(paquete_tcp: &PaqueteTcp) -> Vec<String> {
        let mut campos_cabecera_tcp: Vec<String> = Vec::new();
        campos_cabecera_tcp.push(format!("Source port: {}",paquete_tcp.source_port));
        campos_cabecera_tcp.push(format!("Destination port: {}",paquete_tcp.destination_port));
        campos_cabecera_tcp.push(format!("Sequence number (raw): {}",paquete_tcp.sequence));
        campos_cabecera_tcp.push(format!("Flags: {:?}",paquete_tcp.flags));
        return campos_cabecera_tcp;
    }

    pub fn construir_cabecera_tcp(paquete_tcp: &PaqueteTcp) -> Cabecera {
        let titulo_cabecera_tcp : String = Self::construir_titulo_tcp(paquete_tcp);
        let campos : Vec<String> = Self::construir_campos_cabecera_tcp(paquete_tcp);
        Cabecera {
            titulo : titulo_cabecera_tcp,
            campos : campos,
            desplegada : false,
        }
    }

    fn construir_campos_cabcera_udp(paquete_udp: &PaqueteUdp) -> Vec<String> {
        let mut campos_cabecera_udp: Vec<String> = Vec::new();
        campos_cabecera_udp.push(format!("Source Port: {}", paquete_udp.source_port));
        campos_cabecera_udp.push(format!("Destination Port: {}", paquete_udp.destination_port));
        campos_cabecera_udp.push(format!("UDP Payload ({} bytes)", paquete_udp.data));
        return campos_cabecera_udp
    }

    pub fn construir_cabecera_udp(paquete_udp: &PaqueteUdp) -> Cabecera {
        let titulo_cabecera_udp = format!("User Datagram Protocol, Src port: {}, Dst Port: {}", paquete_udp.source_port, paquete_udp.destination_port);
        let campos : Vec<String> = Self::construir_campos_cabcera_udp(paquete_udp);
        Cabecera {
            titulo : titulo_cabecera_udp,
            campos : campos,
            desplegada : false,
        }
    }

    pub fn construir_campos_cabcera_data_udp(paquete_udp: &PaqueteUdp) -> Vec<String> {
        let mut campos_cabecera_data_udp: Vec<String> = Vec::new();
        campos_cabecera_data_udp.push(format!("[Length {}]", paquete_udp.data));
        return campos_cabecera_data_udp;
    }

    pub fn construir_cabecera_data_udp(paquete_udp: &PaqueteUdp) -> Cabecera {
        let titulo_cabecera_data_udp = format!("Data ({} bytes)", paquete_udp.data);
        let campos : Vec<String> = Self::construir_campos_cabcera_data_udp(paquete_udp);
        Cabecera {
            titulo : titulo_cabecera_data_udp,
            campos : campos,
            desplegada : false,
        }
    }


}

#[derive(PartialEq)]
pub struct CabecerasDePaquete{
    pub elementos : Vec<Cabecera>,
}

impl CabecerasDePaquete {
    pub fn new(paquete: &Paquete) -> CabecerasDePaquete{
        let mut cabeceras: Vec<Cabecera> = Vec::new();
        let cabecera_frame: Cabecera = Cabecera::construir_cabecera_frame(paquete);
        let cabecera_ethernet: Cabecera = Cabecera::construir_cabecera_ethernet(paquete); 
        cabeceras.push(cabecera_frame);
        cabeceras.push(cabecera_ethernet);
        match &paquete.tipo {
            TipoPaquete::Arp(datos_arp) => {
                cabeceras.push(Cabecera::construir_cabecera_arp( datos_arp));
            },
            
            TipoPaquete::Icmp(datos_icmp) => {
                cabeceras.push(Cabecera::construir_cabecera_ipv4(paquete));
                cabeceras.push(Cabecera::construir_cabecera_icmp(datos_icmp));
            }
            
            TipoPaquete::Tcp(datos_tcp) => {
                cabeceras.push(Cabecera::construir_cabecera_ipv4(paquete));
                cabeceras.push(Cabecera::construir_cabecera_tcp(datos_tcp));
            }
            
            TipoPaquete::Udp(datos_udp) => {
                cabeceras.push(Cabecera::construir_cabecera_ipv4(paquete));
                cabeceras.push(Cabecera::construir_cabecera_udp(datos_udp));
                cabeceras.push(Cabecera::construir_cabecera_data_udp(datos_udp));
            }

            _ => {}
        }
        CabecerasDePaquete { 
            elementos : cabeceras,
        }
    }

    pub fn elementos_visibles(&self) -> Vec<ElementosCabecera> {
        let mut elementos_visibles : Vec<ElementosCabecera> = Vec::new();
        for (indice_titulo_cabecera, cabecera) in self.elementos.iter().enumerate() {
            elementos_visibles.push(ElementosCabecera::Titulo(indice_titulo_cabecera));

            if cabecera.desplegada {
                for indice_campo in 0..cabecera.campos.len() {
                    elementos_visibles.push(ElementosCabecera::Campos(indice_titulo_cabecera, indice_campo));
                }
            }
        }
        elementos_visibles
    }
}