use crate::config::{ColoresProtocolos, Configuracion, cargar_configuracion};

#[test]
fn test_cargar_configuracion() {
    let configuracion = cargar_configuracion().unwrap();

    assert_eq!(configuracion.colores_protocolos.len(), 4);

    let tcp: &ColoresProtocolos = configuracion.colores_protocolos.get("TCP").unwrap();
    assert_eq!(tcp.color_letra, "black");
    assert_eq!(tcp.color_fondo, "green");

    let udp: &ColoresProtocolos = configuracion.colores_protocolos.get("UDP").unwrap();
    assert_eq!(udp.color_letra, "white");
    assert_eq!(udp.color_fondo, "red");

    let icmp: &ColoresProtocolos = configuracion.colores_protocolos.get("ICMP").unwrap();
    assert_eq!(icmp.color_letra, "green");
    assert_eq!(icmp.color_fondo, "black");

    let arp: &ColoresProtocolos = configuracion.colores_protocolos.get("ARP").unwrap();
    assert_eq!(arp.color_letra, "black");
    assert_eq!(arp.color_fondo, "yellow");
}
#[test]
fn test_protocolo_no_existe_en_configuracion() {
    let configuracion : Configuracion = cargar_configuracion().unwrap();
    let http : Option<&ColoresProtocolos> = configuracion.colores_protocolos.get("HTTP");

    assert!(http.is_none());
}