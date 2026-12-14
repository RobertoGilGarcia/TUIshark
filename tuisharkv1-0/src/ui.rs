use std::rc::Rc;

use crossterm::terminal::ClearType::All;
use ratatui::buffer::Buffer;
use ratatui::style::Color; 
use ratatui::style::Style;
use ratatui::widgets::Block;
use ratatui::widgets::Cell;
use ratatui::widgets::List;
use ratatui::widgets::ListItem;
use ratatui::widgets::Row;
use ratatui::widgets::StatefulWidget;
use ratatui::widgets::Table;
use ratatui::widgets::Widget;
use ratatui::text::Text;

use ratatui::layout::{Constraint, Direction, Layout, Rect};

use crate::packet::Paquete;
use crate::config::Configuracion;
use crate::header::CabecerasDePaquete;
use crate::app::App;
use crate::header::ElementosCabecera;
use crate::packet::PaqueteEthernet;

const REGION_PAQUETES : Regiones = Regiones::Paquetes;
const REGION_CABECERAS : Regiones = Regiones::Cabeceras;

const BLANCO_PURO: Color = Color::Rgb(255, 255, 255);
const NEGRO_PURO: Color = Color::Rgb(0, 0, 0);
const AZUL_SELECCIONADO: Color = Color::Blue;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Regiones {
    #[default]
    Paquetes,
    Cabeceras,
}

impl App {
    pub fn obtener_lista_cabeceras_visibles(cabeceras : &CabecerasDePaquete) -> List<'static> {
        let mut items_lista: Vec<ListItem> = Vec::new();
        for elemento_cabecera in cabeceras.elementos_visibles() {
            let texto_visible = match elemento_cabecera {
                ElementosCabecera::Titulo(indice_titulo) => {
                    let cabecera_visible = &cabeceras.elementos[indice_titulo];
                    let simbolo: &str = if cabecera_visible.desplegada {"▼"} else {"▶"};
                    format!("{} {}", simbolo, cabecera_visible.titulo)
                }
                ElementosCabecera::Campos(indice_cabecera, indice_campo ) => {
                    let campo_visible = &cabeceras.elementos[indice_cabecera].campos[indice_campo];
                    format!("   {}", campo_visible)
                }
            };
            items_lista.push(ListItem::new(texto_visible));
        }
        return List::new(items_lista);
    }

    pub fn construir_tabla_paquetes(paquetes: &[Paquete], configuracion: &Configuracion) -> Table<'static> {
        //let tabla : Table<'static> = 
        let banner = Row::new(vec![
            "No.",
            "Time",
            "Source",
            "Destination",
            "Protocol",
            "Length",
            "Info",
        ]).style(Style::default().fg(NEGRO_PURO).bg(Color::Rgb(211, 211, 211)));
        let mut filas_paquetes : Vec<Row> = Vec::new();
        for paquete in paquetes.iter() {
            let estilo = match configuracion.colores_protocolos.get(&paquete.protocol) {
                Some(colores) => Style::default().fg(colores.color_letra).bg(colores.color_fondo),
                None => Style::default(),
            };
            let fila = Row::new(vec![
                Cell::from(paquete.num.to_string()),
                Cell::from(paquete.time.clone()),
                Cell::from(paquete.source.clone()),
                Cell::from(paquete.destination.clone()),
                Cell::from(paquete.protocol.clone()),
                Cell::from(paquete.length.to_string()),
                Cell::from(paquete.info.clone()),
            ]).style(estilo);

            filas_paquetes.push(fila);
        }
        let tabla: Table<'static> = Table::new(filas_paquetes,
        [
            Constraint::Length(5),
            Constraint::Length(10),
            Constraint::Length(18),
            Constraint::Length(18),
            Constraint::Length(10),
            Constraint::Length(8),
            Constraint::Min(10),
        ],
        ).header(banner).row_highlight_style(Style::default().bg(AZUL_SELECCIONADO).fg(BLANCO_PURO));

        return tabla;
    }

    pub fn dibujar_paquetes(&mut self, area_bloque: Rect , buf:&mut Buffer) {
        StatefulWidget::render(&self.tabla_paquetes, area_bloque, buf, &mut self.estado_tabla_paquetes);
    }

    pub fn dibujar_cabeceras(&mut self, area_bloque: Rect, buf: &mut Buffer) {
        if let Some(cabeceras) = &self.cabeceras_de_paquete_seleccionado {
            let mut lista_cabeceras = Self::obtener_lista_cabeceras_visibles(cabeceras);
            lista_cabeceras = lista_cabeceras.highlight_style(Style::default().bg(AZUL_SELECCIONADO).fg(BLANCO_PURO));
            StatefulWidget::render(lista_cabeceras, area_bloque, buf, &mut self.estado_lista_cabeceras);
        }
    }

    
    pub fn dibujar_datos_en_bloque(&mut self, area_bloque: Rect, buf: &mut Buffer, region: Regiones) {
        match region {
            Regiones::Paquetes => {self.dibujar_paquetes(area_bloque, buf);},
            Regiones::Cabeceras => {self.dibujar_cabeceras(area_bloque, buf);},
        }
    }

    pub fn dibujar_bloques(&mut self, regiones: &Rc<[Rect]>, buf: &mut Buffer) {
        //PAQUETES
        let color_borde_bloque_arriba = if self.region_actual == Regiones::Paquetes {Color::Red} else {Color::default()};
        let bloque_arriba = Block::bordered().title("PAQUETES").border_style(Style::default().fg(color_borde_bloque_arriba)); // Se le puede añadir .title("PAQUETES"), pero en wireshark no hay ese nombre, son solo selectores
        let area_bloque_arriba = bloque_arriba.inner(regiones[0]);
        bloque_arriba.render(regiones[0], buf);
        self.dibujar_datos_en_bloque(area_bloque_arriba, buf, REGION_PAQUETES);

        //CABECERAS
        let color_borde_bloque_abajo = if self.region_actual == Regiones::Cabeceras {Color::Red} else {Color::default()};
        let bloque_abajo = Block::bordered().title("CABECERAS").border_style(Style::default().fg(color_borde_bloque_abajo)); // titulo orientativo
        let area_bloque_abajo = bloque_abajo.inner(regiones[1]);
        bloque_abajo.render(regiones[1], buf);
        self.dibujar_datos_en_bloque(area_bloque_abajo, buf, REGION_CABECERAS);
    }
}

impl Widget for &mut App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::default()// definimos layout, lo cual hace que se establezcan las normas para dividir en regiones el area de la terminal
                            .direction(Direction::Vertical)
                            .constraints(vec![Constraint::Percentage(50), Constraint::Percentage(50)]);
        let regiones = layout.split(area); // dividimos el layout definido en regiones con split, que sigue las normas del layout para dibujar, devuelve un "array" de regiones
        self.dibujar_bloques(&regiones, buf);
    }
}