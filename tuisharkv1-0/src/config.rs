use serde::Deserialize;
use std::collections::HashMap;


const FICHERO_COLORES: &str = "colors.yaml";

#[derive(Debug, Deserialize, PartialEq, Default)]
pub struct ColoresProtocolos {
    pub color_letra: String,
    pub color_fondo: String,
}

#[derive(Debug, Deserialize, PartialEq, Default)]
pub struct Configuracion {
    pub colores_protocolos : HashMap<String, ColoresProtocolos>
}

pub fn cargar_configuracion() -> Result<Configuracion, Box<dyn std::error::Error>> {
    let fichero_configuracion: String = std::fs::read_to_string(FICHERO_COLORES)?;
    let configuracion: Configuracion = serde_yaml::from_str(&fichero_configuracion)?;
    Ok(configuracion)
}