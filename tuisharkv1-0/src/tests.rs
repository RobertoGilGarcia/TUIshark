use crate::config::ColoresProtocolos;
use crate::config::Configuracion;
use crate::config::cargar_configuracion;

use ratatui::style::Color;

// Comprueba que se lea correctamente el fichero colors.yaml
#[test]
fn test_cargar_configuracion() {
    let configuracion: Configuracion = cargar_configuracion().unwrap();

    assert_eq!(configuracion.colores_protocolos.len(), 4);

    let tcp: &ColoresProtocolos = configuracion.colores_protocolos.get("TCP").unwrap();
    assert_eq!(tcp.color_letra, Color::Black);
    assert_eq!(tcp.color_fondo, Color::Green);

    let udp: &ColoresProtocolos = configuracion.colores_protocolos.get("UDP").unwrap();
    assert_eq!(udp.color_letra, Color::White);
    assert_eq!(udp.color_fondo, Color::Red);

    let icmp: &ColoresProtocolos = configuracion.colores_protocolos.get("ICMP").unwrap();
    assert_eq!(icmp.color_letra, Color::Green);
    assert_eq!(icmp.color_fondo, Color::Black);

    let arp: &ColoresProtocolos = configuracion.colores_protocolos.get("ARP").unwrap();
    assert_eq!(arp.color_letra, Color::Black);
    assert_eq!(arp.color_fondo, Color::Yellow);
}

// Comprueba que si no hay un protocolo con configuración en colors.yaml devuelva None dentro del Result
#[test]
fn test_protocolo_no_existe_en_configuracion() {
    let configuracion : Configuracion = cargar_configuracion().unwrap();
    let http : Option<&ColoresProtocolos> = configuracion.colores_protocolos.get("HTTP");

    assert!(http.is_none());
}