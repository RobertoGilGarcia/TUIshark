use serde::Deserialize;
use std::collections::HashMap;

use ratatui::style::Color;

const FICHERO_COLORES: &str = "colors.yaml";

#[derive(Debug, Deserialize, PartialEq, Default)]
pub struct ColoresProtocolos {
    pub color_letra: Color,
    pub color_fondo: Color,
}

// Configuracion general, colores_protocolos es un HashMap del tipo Protocolo - ColoresProtocolos
// donde ColoresProtocolos incluye el color de la letra y el color del fondo
#[derive(Debug, Deserialize, PartialEq, Default)]
pub struct Configuracion {
    pub colores_protocolos : HashMap<String, ColoresProtocolos>
}

// Deserializa color.yaml a formato Configuracion propio para poder 
// utilizar el yaml con estructuras de datos de rust
pub fn cargar_configuracion() -> Result<Configuracion, Box<dyn std::error::Error>> {
    let fichero_configuracion: String = std::fs::read_to_string(FICHERO_COLORES)?;
    let configuracion: Configuracion = serde_yaml::from_str(&fichero_configuracion)?;
    Ok(configuracion)
}