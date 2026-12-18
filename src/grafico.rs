
use crate::nucleo::demo;
pub fn chart_svg() -> String {
    let data = demo();
    let h = 90 + data.items.len() * 52;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 920 {h}\" role=\"img\" aria-label=\"ARA 1567 demo scores\">\
<rect width=\"920\" height=\"{h}\" rx=\"24\" fill=\"#0b0f17\"/>\
<text x=\"36\" y=\"44\" fill=\"#f2f5f9\" font-size=\"26\" font-weight=\"bold\">ARA 1567 · Music Rights Notebook — demo scores</text>");
    for (i, it) in data.items.iter().enumerate() {
        let y = 76 + i * 52;
        let bw = (520.0 * it.score / 100.0) as i64;
        let name: String = it.name.chars().take(34).collect::<String>()
            .replace('&', "&amp;").replace('<', "&lt;");
        out += &format!(
            "<text x=\"36\" y=\"{}\" fill=\"#e6edf5\" font-size=\"16\">{}</text>\
<rect x=\"330\" y=\"{}\" width=\"520\" height=\"24\" rx=\"12\" fill=\"#232b3a\"/>\
<rect x=\"330\" y=\"{}\" width=\"{}\" height=\"24\" rx=\"12\" fill=\"#a78bfa\"/>\
<text x=\"862\" y=\"{}\" fill=\"#a78bfa\" font-size=\"16\" font-weight=\"bold\">{}</text>",
            y + 20, name, y, y, bw, y + 19, it.score);
    }
    out += "</svg>\n";
    out
}
