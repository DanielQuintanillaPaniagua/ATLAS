//! Búsqueda y paginación de las listas.

use serde::Deserialize;

pub const PAGE_SIZE: usize = 10;

#[derive(Deserialize)]
pub struct ListParams {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    page: Option<u32>,
}

impl ListParams {
    pub fn page(&self) -> u32 {
        self.page.unwrap_or(1).max(1)
    }

    pub fn offset(&self) -> i64 {
        i64::from(self.page() - 1) * PAGE_SIZE as i64
    }

    /// Filas a pedir: una de más para saber si hay otra página.
    pub fn limit(&self) -> i64 {
        PAGE_SIZE as i64 + 1
    }
}

/// Botones "Anterior" y "Siguiente". Recorta la fila que sobraba.
pub fn paginate<T>(rows: &mut Vec<T>, params: &ListParams, url: &str, target: &str) -> String {
    let has_next = rows.len() > PAGE_SIZE;
    rows.truncate(PAGE_SIZE);
    let page = params.page();
    let button = |to: u32, text: &str| {
        format!("<button hx-get='{url}?page={to}' hx-target='#{target}'>{text}</button>")
    };

    let mut html = String::from("<p>");
    if page > 1 {
        html.push_str(&button(page - 1, "Anterior"));
    }
    html.push_str(&format!(" Página {page} "));
    if has_next {
        html.push_str(&button(page + 1, "Siguiente"));
    }
    html.push_str("</p>");
    html
}
