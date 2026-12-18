//! Deterministic SVG chart generated from the demo data.
use crate::json::{escape, fmt_num};
use crate::nucleo::demo_bars;

pub fn grafico_svg() -> String {
    let bars = demo_bars();
    let max = bars.iter().map(|b| b.1).fold(1.0f64, f64::max);
    let h = 90 + bars.len() * 54;
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {}\" font-family=\"sans-serif\">\n<rect width=\"760\" height=\"{}\" fill=\"#0b0f17\"/>\n<text x=\"36\" y=\"44\" font-size=\"24\" font-weight=\"bold\" fill=\"#e8edf5\">ara1959 · Plant-Based Protein Planner</text>\n",
        h, h
    );
    for (i, (label, value, unit)) in bars.iter().enumerate() {
        let y = 76 + i * 54;
        let w = (value / max * 430.0).max(2.0);
        s.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-size=\"15\" fill=\"#9fb0c7\">{}</text>\n<rect x=\"36\" y=\"{}\" width=\"{:.1}\" height=\"20\" rx=\"10\" fill=\"#f87171\"/>\n<text x=\"{:.1}\" y=\"{}\" font-size=\"15\" font-weight=\"bold\" fill=\"#e8edf5\">{} {}</text>\n",
            y, escape(label), y + 8, w, 48.0 + w, y + 24, fmt_num(*value), escape(unit)
        ));
    }
    s.push_str("</svg>\n");
    s
}
