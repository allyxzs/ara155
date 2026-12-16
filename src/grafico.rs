//! Gráfico SVG determinístico: falsos amigos por tema.
use crate::nucleo::{FALSOS, TEMAS};
pub fn grafico_svg() -> String {
    let contagens: Vec<usize> = TEMAS.iter()
        .map(|t| FALSOS.iter().filter(|f| f.tema == *t).count()).collect();
    let maior = *contagens.iter().max().unwrap_or(&1) as f64;
    let mut linhas = String::new();
    for (i, (tema, n)) in TEMAS.iter().zip(&contagens).enumerate() {
        let y = 86 + i * 40;
        let w = (420.0 * *n as f64 / maior) as usize;
        linhas.push_str(&format!(
            "<text x=\"36\" y=\"{}\" class=\"rot\">{tema}</text>\
             <rect x=\"170\" y=\"{y}\" width=\"{w}\" height=\"26\" rx=\"13\" fill=\"url(#g)\"/>\
             <text x=\"{}\" y=\"{}\" class=\"num\">{n}</text>", y + 18, 186 + w, y + 18));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"480\" viewBox=\"0 0 760 480\">\
<defs><linearGradient id=\"g\" x1=\"0\" x2=\"1\"><stop offset=\"0\" stop-color=\"#9a3412\"/>\
<stop offset=\"1\" stop-color=\"#fb923c\"/></linearGradient></defs>\
<rect width=\"760\" height=\"480\" rx=\"24\" fill=\"#160709\"/>\
<style>.tit{{font:700 26px system-ui;fill:#ffedd5}}.rot{{font:16px system-ui;fill:#fed7aa}}\
.num{{font:700 18px system-ui;fill:#fb923c}}.sub{{font:14px system-ui;fill:#fdba74}}</style>\
<text x=\"36\" y=\"44\" class=\"tit\">ARA 155 · Espanhol Essencial</text>\
<text x=\"36\" y=\"68\" class=\"sub\">Falsos amigos por tema (20 no total)</text>{linhas}</svg>\n")
}
