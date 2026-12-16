//! grafico.svg gerado pelo próprio código: a folha do boletim da demo,
//! com as notas das disciplinas lançadas à caneta e o carimbo torto.
//! Determinístico byte a byte.

use crate::exemplo::boletim_demo;
use crate::nucleo::{fmt1, Boletim};

fn cor_nota(nota: f64) -> &'static str {
    if nota >= 7.0 {
        "#1d4e9e" // caneta azul
    } else if nota >= 5.0 {
        "#b06a00" // lápis de cor laranja
    } else {
        "#c0272d" // caneta vermelha
    }
}

pub fn grafico_svg() -> String {
    grafico_de(&boletim_demo())
}

pub fn grafico_de(b: &Boletim) -> String {
    let mut svg = String::new();
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 820 460\">\n");
    // carteira escolar ao fundo
    svg.push_str("<rect width=\"820\" height=\"460\" fill=\"#8a6b4a\"/>\n");
    for i in 0..6 {
        svg.push_str(&format!(
            "<line x1=\"0\" y1=\"{}\" x2=\"820\" y2=\"{}\" stroke=\"#7a5d3f\" stroke-width=\"3\"/>\n",
            40 + i * 76,
            40 + i * 76
        ));
    }
    // folha do boletim, levemente torta sobre a carteira
    svg.push_str("<g transform=\"rotate(-1.2 410 230)\">\n");
    svg.push_str("<rect x=\"90\" y=\"26\" width=\"640\" height=\"408\" fill=\"#fdfaf0\" stroke=\"#c9bfa5\" stroke-width=\"2\"/>\n");
    // margem vermelha e pautas
    svg.push_str("<line x1=\"140\" y1=\"26\" x2=\"140\" y2=\"434\" stroke=\"#e5a3a3\" stroke-width=\"2\"/>\n");
    for i in 0..11 {
        let y = 120 + i * 30;
        svg.push_str(&format!(
            "<line x1=\"90\" y1=\"{y}\" x2=\"730\" y2=\"{y}\" stroke=\"#b9cfe3\" stroke-width=\"1.5\"/>\n"
        ));
    }
    // furos de fichário
    for y in [80, 230, 380] {
        svg.push_str(&format!(
            "<circle cx=\"115\" cy=\"{y}\" r=\"9\" fill=\"#8a6b4a\" stroke=\"#c9bfa5\" stroke-width=\"2\"/>\n"
        ));
    }
    // cabeçalho da escola
    svg.push_str("<text x=\"410\" y=\"62\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"15\" letter-spacing=\"3\" fill=\"#5b4a33\">ESCOLA DE ENGENHARIA DE SOFTWARE</text>\n");
    svg.push_str("<text x=\"410\" y=\"92\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"27\" fill=\"#2e2a24\">Boletim da suíte — ARA 751</text>\n");
    svg.push_str(&format!(
        "<text x=\"160\" y=\"114\" font-family=\"Georgia, serif\" font-size=\"15\" fill=\"#5b4a33\">aluna: suíte \"{}\" · {} testes · referência {}</text>\n",
        b.suite, b.total_testes, b.data_referencia
    ));
    // linhas das disciplinas: nome, barra-nota e nota à caneta
    for (i, d) in b.disciplinas.iter().enumerate() {
        let y = 150 + i * 42;
        svg.push_str(&format!(
            "<text x=\"160\" y=\"{}\" font-family=\"Georgia, serif\" font-size=\"19\" fill=\"#2e2a24\">{}</text>\n",
            y + 6,
            d.nome
        ));
        // trilho da nota (0 a 10) com a marca do 7
        svg.push_str(&format!(
            "<rect x=\"330\" y=\"{}\" width=\"250\" height=\"16\" fill=\"#efe8d5\" stroke=\"#c9bfa5\"/>\n",
            y - 8
        ));
        svg.push_str(&format!(
            "<rect x=\"330\" y=\"{}\" width=\"{:.1}\" height=\"16\" fill=\"{}\"/>\n",
            y - 8,
            d.nota * 25.0,
            cor_nota(d.nota)
        ));
        svg.push_str(&format!(
            "<line x1=\"505\" y1=\"{}\" x2=\"505\" y2=\"{}\" stroke=\"#2e2a24\" stroke-width=\"2\"/>\n",
            y - 12,
            y + 12
        ));
        svg.push_str(&format!(
            "<text x=\"600\" y=\"{}\" font-family=\"Georgia, serif\" font-size=\"24\" fill=\"{}\">{} ({})</text>\n",
            y + 7,
            cor_nota(d.nota),
            fmt1(d.nota),
            d.conceito
        ));
    }
    svg.push_str("<text x=\"505\" y=\"140\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"12\" fill=\"#5b4a33\">média 7</text>\n");
    // média final e assinatura
    svg.push_str(&format!(
        "<text x=\"160\" y=\"392\" font-family=\"Georgia, serif\" font-size=\"20\" fill=\"#2e2a24\">Média final: <tspan fill=\"{}\" font-size=\"26\">{}</tspan> (conceito {})</text>\n",
        cor_nota(b.nota_final),
        fmt1(b.nota_final),
        b.conceito
    ));
    svg.push_str("<path d=\"M470 400 q18 -22 30 -4 q10 15 26 -6 q14 -18 30 -2\" fill=\"none\" stroke=\"#1d4e9e\" stroke-width=\"2.5\" stroke-linecap=\"round\"/>\n");
    svg.push_str("<line x1=\"460\" y1=\"408\" x2=\"600\" y2=\"408\" stroke=\"#5b4a33\" stroke-width=\"1.5\"/>\n");
    svg.push_str("<text x=\"530\" y=\"424\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-size=\"12\" fill=\"#5b4a33\">assinatura da professora</text>\n");
    // carimbo torto sobre a média
    let cor_carimbo = cor_nota(b.nota_final);
    svg.push_str(&format!(
        "<g transform=\"rotate(-11 620 330)\" opacity=\"0.88\">\n<rect x=\"512\" y=\"302\" width=\"216\" height=\"56\" rx=\"8\" fill=\"none\" stroke=\"{cor_carimbo}\" stroke-width=\"5\"/>\n<text x=\"620\" y=\"340\" text-anchor=\"middle\" font-family=\"Georgia, serif\" font-weight=\"bold\" font-size=\"27\" letter-spacing=\"2\" fill=\"{cor_carimbo}\">{}</text>\n</g>\n",
        b.carimbo
    ));
    svg.push_str("</g>\n</svg>\n");
    svg
}
