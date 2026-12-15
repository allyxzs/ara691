//! Gráfico SVG determinístico gerado pelo próprio agente (demo):
//! barras de tarefas por status, como adesivos colados na mala.

use crate::nucleo;

pub fn grafico_svg() -> String {
    let v = nucleo::parse_viagem(nucleo::DEMO_JSON).expect("demo válida");
    let status: [(&str, &str); 5] = [
        ("feita", "#2e7d6b"),
        ("vencida", "#b5533c"),
        ("hoje", "#c9932b"),
        ("próxima", "#d97b29"),
        ("ok", "#3a6ea5"),
    ];
    let valores: Vec<(&str, usize, &str)> = status
        .iter()
        .map(|(nome, cor)| {
            (
                *nome,
                v.tarefas
                    .iter()
                    .filter(|t| nucleo::status_tarefa(t, v.referencia) == *nome)
                    .count(),
                *cor,
            )
        })
        .collect();
    let maior = valores.iter().map(|x| x.1).max().unwrap_or(1).max(1);
    let mut barras = String::new();
    let mut y = 118;
    for (nome, valor, cor) in &valores {
        let largura = 400 * valor / maior;
        barras.push_str(&format!(
            "<ellipse cx=\"86\" cy=\"{}\" rx=\"46\" ry=\"15\" fill=\"{cor}\"/>\n\
             <text x=\"86\" y=\"{}\" font-size=\"13\" fill=\"#fff8e6\" text-anchor=\"middle\">{nome}</text>\n\
             <rect x=\"150\" y=\"{y}\" width=\"{largura}\" height=\"22\" rx=\"11\" fill=\"{cor}\"/>\n\
             <text x=\"{}\" y=\"{}\" font-size=\"15\" fill=\"#2b2118\">{valor}</text>\n",
            y + 11,
            y + 16,
            162 + largura,
            y + 16
        ));
        y += 38;
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"400\" \
         viewBox=\"0 0 720 400\" font-family=\"Georgia, serif\">\n\
         <rect width=\"720\" height=\"400\" fill=\"#f3e7d3\"/>\n\
         <rect x=\"18\" y=\"14\" width=\"684\" height=\"372\" rx=\"26\" fill=\"none\" \
         stroke=\"#7c4f24\" stroke-width=\"5\" stroke-dasharray=\"10 7\"/>\n\
         <text x=\"40\" y=\"52\" font-size=\"24\" fill=\"#2b2118\">ARA 691 — Automações de Viagem</text>\n\
         <text x=\"40\" y=\"80\" font-size=\"15\" fill=\"#6a5a44\">demo local (Lisboa): {} tarefas · \
         {}% prontas · {} dias até a partida · {} lembretes</text>\n\
         {barras}\
         <text x=\"40\" y=\"352\" font-size=\"14\" fill=\"#6a5a44\">tarefas por status na referência {}</text>\n\
         </svg>\n",
        v.tarefas.len(),
        nucleo::progresso_percentual(&v),
        v.partida.diferenca(v.referencia),
        nucleo::lembretes(&v).len(),
        v.referencia.iso()
    )
}
