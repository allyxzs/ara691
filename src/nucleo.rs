//! Núcleo do ARA 691 — Automações de Viagem.
//!
//! Prepara (localmente, sem reservar nada) o check-in, os documentos e o
//! roteiro de uma viagem descrita em JSON: checklist com prazos e status,
//! lembretes calculados, alerta de validade de documentos (regra dos
//! 6 meses) e roteiro agrupado por dia com avisos.
//!
//! Datas civis próprias (algoritmo days-from-civil), sem crates.

use crate::json::{self, Valor};

pub const VERSAO: &str = "1.0.0";
pub const CATEGORIAS: [&str; 6] = [
    "documento",
    "check-in",
    "reserva",
    "mala",
    "saude",
    "dinheiro",
];
/// Antecedências (dias antes do prazo) de cada lembrete calculado.
pub const ANTECEDENCIAS: [i64; 3] = [7, 1, 0];
/// Regra dos 6 meses: validade mínima recomendada após o retorno.
pub const DIAS_SEIS_MESES: i64 = 180;

// ---------------------------------------------------------------- datas

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Data {
    pub ano: i64,
    pub mes: u32,
    pub dia: u32,
}

pub fn bissexto(ano: i64) -> bool {
    (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0
}

pub fn dias_no_mes(ano: i64, mes: u32) -> u32 {
    match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if bissexto(ano) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Dias desde 1970-01-01 (days-from-civil de Howard Hinnant).
pub fn para_dias(d: Data) -> i64 {
    let y = if d.mes <= 2 { d.ano - 1 } else { d.ano };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = ((d.mes + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + d.dia as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn de_dias(z: i64) -> Data {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    Data {
        ano: if mes <= 2 { y + 1 } else { y },
        mes,
        dia,
    }
}

impl Data {
    pub fn parse(s: &str) -> Result<Data, String> {
        let partes: Vec<&str> = s.trim().split('-').collect();
        if partes.len() != 3
            || partes[0].len() != 4
            || partes[1].len() != 2
            || partes[2].len() != 2
            || !partes.iter().all(|p| p.chars().all(|c| c.is_ascii_digit()))
        {
            return Err(format!("data inválida {s:?} (use AAAA-MM-DD)"));
        }
        let ano: i64 = partes[0].parse().map_err(|_| "ano inválido")?;
        let mes: u32 = partes[1].parse().map_err(|_| "mês inválido")?;
        let dia: u32 = partes[2].parse().map_err(|_| "dia inválido")?;
        if !(1..=12).contains(&mes) || dia < 1 || dia > dias_no_mes(ano, mes) {
            return Err(format!("data inexistente: {s}"));
        }
        Ok(Data { ano, mes, dia })
    }
    pub fn somar(self, dias: i64) -> Data {
        de_dias(para_dias(self) + dias)
    }
    /// self − outra, em dias.
    pub fn diferenca(self, outra: Data) -> i64 {
        para_dias(self) - para_dias(outra)
    }
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.ano, self.mes, self.dia)
    }
}

// ---------------------------------------------------------------- modelo

#[derive(Debug, Clone)]
pub struct Tarefa {
    pub titulo: String,
    pub categoria: String,
    pub prazo: Data,
    pub feita: bool,
}

#[derive(Debug, Clone)]
pub struct Documento {
    pub nome: String,
    pub validade: Data,
}

#[derive(Debug, Clone)]
pub struct ItemRoteiro {
    pub data: Data,
    pub titulo: String,
    pub local: String,
}

#[derive(Debug, Clone)]
pub struct Viagem {
    pub destino: String,
    pub partida: Data,
    pub retorno: Data,
    pub referencia: Data,
    pub tarefas: Vec<Tarefa>,
    pub documentos: Vec<Documento>,
    pub roteiro: Vec<ItemRoteiro>,
}

fn campo_texto(obj: &Valor, chave: &str) -> Result<String, String> {
    obj.get(chave)
        .and_then(|v| v.texto())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("campo obrigatório ausente ou vazio: {chave}"))
}

fn campo_data(obj: &Valor, chave: &str) -> Result<Data, String> {
    Data::parse(&campo_texto(obj, chave)?).map_err(|e| format!("{chave}: {e}"))
}

/// Lê a viagem do JSON de entrada (ver exemplo/viagem.json).
pub fn parse_viagem(entrada: &str) -> Result<Viagem, String> {
    let raiz = json::parse(entrada)?;
    if !matches!(raiz, Valor::Objeto(_)) {
        return Err("a viagem deve ser um objeto JSON".to_string());
    }
    let destino = campo_texto(&raiz, "destino")?;
    let partida = campo_data(&raiz, "partida")?;
    let retorno = campo_data(&raiz, "retorno")?;
    if retorno < partida {
        return Err("retorno antes da partida".to_string());
    }
    let referencia = match raiz.get("referencia") {
        Some(v) => Data::parse(v.texto().ok_or("referencia deve ser texto AAAA-MM-DD")?)
            .map_err(|e| format!("referencia: {e}"))?,
        None => partida,
    };

    let mut tarefas = Vec::new();
    if let Some(lista) = raiz.get("tarefas") {
        for (idx, item) in lista
            .lista()
            .ok_or("tarefas deve ser uma lista")?
            .iter()
            .enumerate()
        {
            let titulo = campo_texto(item, "titulo")
                .map_err(|e| format!("tarefas[{idx}]: {e}"))?;
            let categoria = campo_texto(item, "categoria")
                .map_err(|e| format!("tarefas[{idx}]: {e}"))?;
            if !CATEGORIAS.contains(&categoria.as_str()) {
                return Err(format!(
                    "tarefas[{idx}]: categoria desconhecida {categoria:?} (use {})",
                    CATEGORIAS.join("|")
                ));
            }
            let prazo = match (item.get("dias_antes"), item.get("data")) {
                (Some(_), Some(_)) => {
                    return Err(format!(
                        "tarefas[{idx}] ({titulo}): use dias_antes OU data, não os dois"
                    ))
                }
                (Some(n), None) => {
                    let n = n
                        .numero()
                        .ok_or_else(|| format!("tarefas[{idx}]: dias_antes deve ser número"))?;
                    if n < 0.0 || n.fract() != 0.0 {
                        return Err(format!(
                            "tarefas[{idx}]: dias_antes deve ser inteiro ≥ 0"
                        ));
                    }
                    partida.somar(-(n as i64))
                }
                (None, Some(d)) => Data::parse(
                    d.texto()
                        .ok_or_else(|| format!("tarefas[{idx}]: data deve ser texto"))?,
                )
                .map_err(|e| format!("tarefas[{idx}]: {e}"))?,
                (None, None) => {
                    return Err(format!(
                        "tarefas[{idx}] ({titulo}): informe dias_antes ou data"
                    ))
                }
            };
            let feita = match item.get("feita") {
                Some(v) => v
                    .bool()
                    .ok_or_else(|| format!("tarefas[{idx}]: feita deve ser true/false"))?,
                None => false,
            };
            tarefas.push(Tarefa {
                titulo,
                categoria,
                prazo,
                feita,
            });
        }
    }

    let mut documentos = Vec::new();
    if let Some(lista) = raiz.get("documentos") {
        for (idx, item) in lista
            .lista()
            .ok_or("documentos deve ser uma lista")?
            .iter()
            .enumerate()
        {
            documentos.push(Documento {
                nome: campo_texto(item, "nome")
                    .map_err(|e| format!("documentos[{idx}]: {e}"))?,
                validade: campo_data(item, "validade")
                    .map_err(|e| format!("documentos[{idx}]: {e}"))?,
            });
        }
    }

    let mut roteiro = Vec::new();
    if let Some(lista) = raiz.get("roteiro") {
        for (idx, item) in lista
            .lista()
            .ok_or("roteiro deve ser uma lista")?
            .iter()
            .enumerate()
        {
            roteiro.push(ItemRoteiro {
                data: campo_data(item, "data").map_err(|e| format!("roteiro[{idx}]: {e}"))?,
                titulo: campo_texto(item, "titulo")
                    .map_err(|e| format!("roteiro[{idx}]: {e}"))?,
                local: item
                    .get("local")
                    .and_then(|v| v.texto())
                    .unwrap_or("")
                    .trim()
                    .to_string(),
            });
        }
    }

    Ok(Viagem {
        destino,
        partida,
        retorno,
        referencia,
        tarefas,
        documentos,
        roteiro,
    })
}

// ---------------------------------------------------------------- análise

/// feita | vencida | hoje | próxima (≤3 dias) | ok
pub fn status_tarefa(t: &Tarefa, referencia: Data) -> &'static str {
    if t.feita {
        return "feita";
    }
    let faltam = t.prazo.diferenca(referencia);
    if faltam < 0 {
        "vencida"
    } else if faltam == 0 {
        "hoje"
    } else if faltam <= 3 {
        "próxima"
    } else {
        "ok"
    }
}

/// Checklist ordenada por prazo (desempate: categoria, título).
pub fn checklist(v: &Viagem) -> Vec<&Tarefa> {
    let mut lista: Vec<&Tarefa> = v.tarefas.iter().collect();
    lista.sort_by(|a, b| {
        a.prazo
            .cmp(&b.prazo)
            .then(a.categoria.cmp(&b.categoria))
            .then(a.titulo.cmp(&b.titulo))
    });
    lista
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lembrete {
    pub data: Data,
    pub titulo: String,
    pub categoria: String,
    pub prazo: Data,
    pub antecedencia_dias: i64,
}

/// Lembretes de tarefas pendentes: 7 dias antes, 1 dia antes e no dia do
/// prazo — só os que não são anteriores à data de referência, ordenados.
pub fn lembretes(v: &Viagem) -> Vec<Lembrete> {
    let mut lista = Vec::new();
    for t in &v.tarefas {
        if t.feita {
            continue;
        }
        for antes in ANTECEDENCIAS {
            let data = t.prazo.somar(-antes);
            if data >= v.referencia {
                lista.push(Lembrete {
                    data,
                    titulo: t.titulo.clone(),
                    categoria: t.categoria.clone(),
                    prazo: t.prazo,
                    antecedencia_dias: antes,
                });
            }
        }
    }
    lista.sort_by(|a, b| {
        a.data
            .cmp(&b.data)
            .then(a.titulo.cmp(&b.titulo))
            .then(b.antecedencia_dias.cmp(&a.antecedencia_dias))
    });
    lista
}

/// ok | alerta_6_meses | vencido
pub fn status_documento(d: &Documento, v: &Viagem) -> &'static str {
    if d.validade < v.referencia {
        "vencido"
    } else if d.validade < v.retorno.somar(DIAS_SEIS_MESES) {
        "alerta_6_meses"
    } else {
        "ok"
    }
}

/// Roteiro ordenado e agrupado por data.
pub fn roteiro_agrupado(v: &Viagem) -> Vec<(Data, Vec<&ItemRoteiro>)> {
    let mut itens: Vec<&ItemRoteiro> = v.roteiro.iter().collect();
    itens.sort_by(|a, b| a.data.cmp(&b.data).then(a.titulo.cmp(&b.titulo)));
    let mut grupos: Vec<(Data, Vec<&ItemRoteiro>)> = Vec::new();
    for item in itens {
        match grupos.last_mut() {
            Some((data, lista)) if *data == item.data => lista.push(item),
            _ => grupos.push((item.data, vec![item])),
        }
    }
    grupos
}

pub fn avisos(v: &Viagem) -> Vec<String> {
    let mut lista = Vec::new();
    for t in checklist(v) {
        if status_tarefa(t, v.referencia) == "vencida" {
            lista.push(format!(
                "tarefa vencida: {} (prazo {}, {} dia(s) atrás)",
                t.titulo,
                t.prazo.iso(),
                v.referencia.diferenca(t.prazo)
            ));
        }
    }
    for d in &v.documentos {
        match status_documento(d, v) {
            "vencido" => lista.push(format!(
                "documento vencido: {} (validade {})",
                d.nome,
                d.validade.iso()
            )),
            "alerta_6_meses" => lista.push(format!(
                "documento com alerta dos 6 meses: {} vence em {} — muitos destinos \
                 pedem validade de pelo menos 6 meses após o retorno ({}); confira a \
                 regra oficial do destino",
                d.nome,
                d.validade.iso(),
                v.retorno.somar(DIAS_SEIS_MESES).iso()
            )),
            _ => {}
        }
    }
    for item in &v.roteiro {
        if item.data < v.partida || item.data > v.retorno {
            lista.push(format!(
                "roteiro fora do período da viagem: {} em {} (viagem de {} a {})",
                item.titulo,
                item.data.iso(),
                v.partida.iso(),
                v.retorno.iso()
            ));
        }
    }
    lista
}

pub fn progresso_percentual(v: &Viagem) -> i64 {
    if v.tarefas.is_empty() {
        return 100;
    }
    let feitas = v.tarefas.iter().filter(|t| t.feita).count() as i64;
    (feitas * 100 + v.tarefas.len() as i64 / 2) / v.tarefas.len() as i64
}

// ---------------------------------------------------------------- saída JSON

fn lembrete_json(l: &Lembrete) -> String {
    format!(
        "{{\"data\":{},\"titulo\":{},\"categoria\":{},\"prazo\":{},\"antecedencia_dias\":{}}}",
        json::texto(&l.data.iso()),
        json::texto(&l.titulo),
        json::texto(&l.categoria),
        json::texto(&l.prazo.iso()),
        l.antecedencia_dias
    )
}

fn roteiro_json(v: &Viagem) -> String {
    let dias: Vec<String> = roteiro_agrupado(v)
        .iter()
        .map(|(data, itens)| {
            let itens: Vec<String> = itens
                .iter()
                .map(|i| {
                    format!(
                        "{{\"titulo\":{},\"local\":{},\"fora_do_periodo\":{}}}",
                        json::texto(&i.titulo),
                        json::texto(&i.local),
                        i.data < v.partida || i.data > v.retorno
                    )
                })
                .collect();
            format!(
                "{{\"data\":{},\"itens\":[{}]}}",
                json::texto(&data.iso()),
                itens.join(",")
            )
        })
        .collect();
    format!("[{}]", dias.join(","))
}

/// Relatório completo da preparação (JSON).
pub fn preparar(v: &Viagem) -> String {
    let total = v.tarefas.len();
    let feitas = v.tarefas.iter().filter(|t| t.feita).count();
    let contar_status = |s: &str| {
        v.tarefas
            .iter()
            .filter(|t| status_tarefa(t, v.referencia) == s)
            .count()
    };
    let por_categoria: Vec<String> = CATEGORIAS
        .iter()
        .filter_map(|cat| {
            let da_cat: Vec<&Tarefa> =
                v.tarefas.iter().filter(|t| &t.categoria == cat).collect();
            if da_cat.is_empty() {
                None
            } else {
                Some(format!(
                    "{{\"categoria\":{},\"total\":{},\"feitas\":{}}}",
                    json::texto(cat),
                    da_cat.len(),
                    da_cat.iter().filter(|t| t.feita).count()
                ))
            }
        })
        .collect();
    let checklist_json: Vec<String> = checklist(v)
        .iter()
        .map(|t| {
            format!(
                "{{\"titulo\":{},\"categoria\":{},\"prazo\":{},\"feita\":{},\"status\":{},\"dias_para_o_prazo\":{}}}",
                json::texto(&t.titulo),
                json::texto(&t.categoria),
                json::texto(&t.prazo.iso()),
                t.feita,
                json::texto(status_tarefa(t, v.referencia)),
                t.prazo.diferenca(v.referencia)
            )
        })
        .collect();
    let lembretes = lembretes(v);
    let lembretes_json: Vec<String> = lembretes.iter().map(lembrete_json).collect();
    let documentos_json: Vec<String> = v
        .documentos
        .iter()
        .map(|d| {
            format!(
                "{{\"nome\":{},\"validade\":{},\"status\":{},\"validade_minima_6_meses\":{}}}",
                json::texto(&d.nome),
                json::texto(&d.validade.iso()),
                json::texto(status_documento(d, v)),
                json::texto(&v.retorno.somar(DIAS_SEIS_MESES).iso())
            )
        })
        .collect();
    let avisos_json: Vec<String> = avisos(v).iter().map(|a| json::texto(a)).collect();

    format!(
        "{{\"agente\":\"ara691\",\"simulacao_local\":true,\
         \"nota\":\"preparação local: nada é reservado, comprado ou enviado; confira regras oficiais de documentos e visto\",\
         \"destino\":{},\"partida\":{},\"retorno\":{},\"referencia\":{},\
         \"dias_ate_partida\":{},\"duracao_dias\":{},\
         \"total_tarefas\":{total},\"feitas\":{feitas},\"pendentes\":{},\
         \"progresso_percentual\":{},\
         \"por_status\":{{\"feita\":{},\"vencida\":{},\"hoje\":{},\"próxima\":{},\"ok\":{}}},\
         \"por_categoria\":[{}],\"checklist\":[{}],\
         \"total_lembretes\":{},\"lembretes\":[{}],\
         \"documentos\":[{}],\"roteiro\":{},\"avisos\":[{}]}}",
        json::texto(&v.destino),
        json::texto(&v.partida.iso()),
        json::texto(&v.retorno.iso()),
        json::texto(&v.referencia.iso()),
        v.partida.diferenca(v.referencia),
        v.retorno.diferenca(v.partida),
        total - feitas,
        progresso_percentual(v),
        contar_status("feita"),
        contar_status("vencida"),
        contar_status("hoje"),
        contar_status("próxima"),
        contar_status("ok"),
        por_categoria.join(","),
        checklist_json.join(","),
        lembretes.len(),
        lembretes_json.join(","),
        documentos_json.join(","),
        roteiro_json(v),
        avisos_json.join(",")
    )
}

pub fn preparar_json(entrada: &str) -> Result<String, String> {
    Ok(preparar(&parse_viagem(entrada)?))
}

pub fn lembretes_json(entrada: &str) -> Result<String, String> {
    let v = parse_viagem(entrada)?;
    let lista = lembretes(&v);
    let itens: Vec<String> = lista.iter().map(lembrete_json).collect();
    Ok(format!(
        "{{\"agente\":\"ara691\",\"destino\":{},\"referencia\":{},\"total\":{},\"lembretes\":[{}]}}",
        json::texto(&v.destino),
        json::texto(&v.referencia.iso()),
        lista.len(),
        itens.join(",")
    ))
}

pub fn roteiro_saida_json(entrada: &str) -> Result<String, String> {
    let v = parse_viagem(entrada)?;
    let avisos_roteiro: Vec<String> = v
        .roteiro
        .iter()
        .filter(|i| i.data < v.partida || i.data > v.retorno)
        .map(|i| {
            json::texto(&format!(
                "fora do período da viagem: {} em {}",
                i.titulo,
                i.data.iso()
            ))
        })
        .collect();
    Ok(format!(
        "{{\"agente\":\"ara691\",\"destino\":{},\"partida\":{},\"retorno\":{},\"total_itens\":{},\"roteiro\":{},\"avisos\":[{}]}}",
        json::texto(&v.destino),
        json::texto(&v.partida.iso()),
        json::texto(&v.retorno.iso()),
        v.roteiro.len(),
        roteiro_json(&v),
        avisos_roteiro.join(",")
    ))
}

// ---------------------------------------------------------------- demo

/// Demo determinística offline: referência fixa 2026-12-15, Lisboa fictícia.
pub const DEMO_JSON: &str = r#"{
  "destino": "Lisboa, Portugal",
  "partida": "2027-01-20",
  "retorno": "2027-01-30",
  "referencia": "2026-12-15",
  "tarefas": [
    {"titulo": "Conferir validade do passaporte", "categoria": "documento", "dias_antes": 45, "feita": false},
    {"titulo": "Reservar hospedagem em Alfama", "categoria": "reserva", "dias_antes": 40, "feita": true},
    {"titulo": "Comprar seguro viagem", "categoria": "saude", "dias_antes": 35, "feita": false},
    {"titulo": "Avisar o banco e separar euros", "categoria": "dinheiro", "dias_antes": 30, "feita": false},
    {"titulo": "Revisar vacinas e remédios da mala", "categoria": "saude", "dias_antes": 20, "feita": true},
    {"titulo": "Imprimir reservas e roteiro", "categoria": "documento", "data": "2027-01-15", "feita": false},
    {"titulo": "Check-in online do voo de ida", "categoria": "check-in", "dias_antes": 2, "feita": false},
    {"titulo": "Montar a mala de mão", "categoria": "mala", "dias_antes": 1, "feita": false}
  ],
  "documentos": [
    {"nome": "Passaporte", "validade": "2027-05-10"},
    {"nome": "CNH", "validade": "2030-03-01"},
    {"nome": "Cartão de vacinação", "validade": "2026-12-01"}
  ],
  "roteiro": [
    {"data": "2027-01-20", "titulo": "Chegada e check-in na hospedagem", "local": "Alfama"},
    {"data": "2027-01-21", "titulo": "Castelo de São Jorge e Alfama a pé", "local": "Alfama"},
    {"data": "2027-01-23", "titulo": "Bate-volta a Sintra", "local": "Sintra"},
    {"data": "2027-01-26", "titulo": "Mosteiro dos Jerónimos e pastéis", "local": "Belém"},
    {"data": "2027-01-30", "titulo": "Voo de volta", "local": "Aeroporto Humberto Delgado"},
    {"data": "2027-02-02", "titulo": "Passeio de barco no Douro", "local": "Porto"}
  ]
}"#;

pub fn demo() -> String {
    preparar_json(DEMO_JSON).expect("demo válida")
}
