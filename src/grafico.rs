//! Gráfico determinístico (SVG gerado pelo próprio código): a taxa de erro
//! janela a janela subindo até a corda reserva ser puxada, com o limite, as
//! barras de p95 ao fundo e o minuto do disparo marcado.

use crate::exemplo::relatorio_demo;
use crate::nucleo::{fmt1, fmt2};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    let r = relatorio_demo();
    let (larg, alt) = (760.0, 420.0);
    let (x0, x1, y0, y1) = (70.0, 720.0, 70.0, 350.0); // área do gráfico
    let max_min = r.janelas.iter().map(|j| j.min).fold(1.0f64, f64::max);
    let max_erro = r.janelas.iter().map(|j| j.erro_pct).fold(4.0f64, f64::max) * 1.15;
    let max_p95 = r.janelas.iter().map(|j| j.p95_ms).fold(1.0f64, f64::max);
    let px = |min: f64| x0 + (x1 - x0) * min / max_min;
    let py = |erro: f64| y1 - (y1 - y0) * erro / max_erro;

    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"420\" viewBox=\"0 0 760 420\">\n<rect width=\"760\" height=\"420\" fill=\"#eaf3f8\"/>\n"
    ));
    s.push_str(&format!(
        "<text x=\"28\" y=\"34\" font-family=\"Georgia,serif\" font-size=\"20\" fill=\"#17324a\">ARA 767 — a queda do deploy {} {} (demo)</text>\n",
        esc(&r.servico),
        esc(&r.versao_nova)
    ));
    s.push_str(&format!(
        "<text x=\"28\" y=\"56\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"#46637c\">decisão {} · gatilho no minuto {} · {} erros excedentes · projeção 30 min: {} sem rollback, {} com</text>\n",
        r.decisao,
        r.minuto_disparo.map(fmt1).unwrap_or_else(|| "—".into()),
        fmt1(r.erros_excedentes),
        fmt1(r.projecao_sem_rollback),
        fmt1(r.projecao_com_rollback)
    ));
    // barras de p95 ao fundo
    for j in &r.janelas {
        let h = (y1 - y0) * j.p95_ms / max_p95;
        s.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"34\" height=\"{:.1}\" fill=\"#b9d2e2\"/>\n",
            px(j.min) - 17.0,
            y1 - h,
            h
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"10\" fill=\"#46637c\" text-anchor=\"middle\">p95 {}</text>\n",
            px(j.min),
            y1 - h - 4.0,
            fmt1(j.p95_ms)
        ));
    }
    // limite de erro (2,00% na demo)
    let limite = 2.0;
    s.push_str(&format!(
        "<line x1=\"{x0}\" y1=\"{:.1}\" x2=\"{x1}\" y2=\"{:.1}\" stroke=\"#b3261e\" stroke-width=\"2\" stroke-dasharray=\"7 5\"/>\n<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"11\" fill=\"#b3261e\">limite de erro {}%</text>\n",
        py(limite),
        py(limite),
        x1 - 150.0,
        py(limite) - 6.0,
        fmt2(limite)
    ));
    // linha da taxa de erro
    let pontos: Vec<String> = r
        .janelas
        .iter()
        .map(|j| format!("{:.1},{:.1}", px(j.min), py(j.erro_pct)))
        .collect();
    s.push_str(&format!(
        "<polyline points=\"{}\" fill=\"none\" stroke=\"#17324a\" stroke-width=\"3\"/>\n",
        pontos.join(" ")
    ));
    for j in &r.janelas {
        let cor = if j.violacoes.is_empty() { "#2e7d32" } else { "#b3261e" };
        s.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"6\" fill=\"{cor}\" stroke=\"#ffffff\" stroke-width=\"2\"/>\n<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"11\" fill=\"#17324a\" text-anchor=\"middle\">{}%</text>\n<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"11\" fill=\"#46637c\" text-anchor=\"middle\">min {}</text>\n",
            px(j.min),
            py(j.erro_pct),
            px(j.min),
            py(j.erro_pct) - 12.0,
            fmt2(j.erro_pct),
            px(j.min),
            y1 + 20.0,
            fmt1(j.min)
        ));
    }
    // a corda do disparo
    if let Some(min) = r.minuto_disparo {
        s.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{y0}\" x2=\"{:.1}\" y2=\"{y1}\" stroke=\"#e07b1f\" stroke-width=\"3\"/>\n<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Georgia,serif\" font-size=\"13\" font-weight=\"bold\" fill=\"#b35a08\" text-anchor=\"middle\">corda puxada · min {}</text>\n",
            px(min),
            px(min),
            px(min),
            y0 - 8.0,
            fmt1(min)
        ));
    }
    s.push_str(&format!(
        "<line x1=\"{x0}\" y1=\"{y1}\" x2=\"{x1}\" y2=\"{y1}\" stroke=\"#17324a\" stroke-width=\"2\"/>\n<text x=\"28\" y=\"{:.1}\" font-family=\"Georgia,serif\" font-size=\"12\" fill=\"#46637c\">barras claras = p95 (ms) · linha = taxa de erro (%) · gráfico determinístico gerado pelo ara767</text>\n</svg>\n",
        alt - 18.0
    ));
    let _ = larg;
    s
}
