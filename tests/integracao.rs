use ara691::{grafico, json, nucleo};
use nucleo::Data;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

fn d(s: &str) -> Data {
    Data::parse(s).unwrap()
}

#[test]
fn datas_bissexto_e_validacao() {
    assert!(nucleo::bissexto(2028));
    assert!(!nucleo::bissexto(2027));
    assert!(!nucleo::bissexto(1900)); // século não divisível por 400
    assert!(nucleo::bissexto(2000));
    assert!(Data::parse("2028-02-29").is_ok());
    assert!(Data::parse("2027-02-29").is_err()); // 2027 não é bissexto
    assert!(Data::parse("2027-04-31").is_err());
    assert!(Data::parse("2027-13-01").is_err());
    assert!(Data::parse("20/01/2027").is_err());
    assert!(Data::parse("2027-1-20").is_err());
}

#[test]
fn datas_somar_e_diferenca() {
    assert_eq!(d("2027-01-20").somar(-45).iso(), "2026-12-06");
    assert_eq!(d("2026-12-15").somar(36).iso(), "2027-01-20");
    assert_eq!(d("2028-02-28").somar(1).iso(), "2028-02-29");
    assert_eq!(d("2027-02-28").somar(1).iso(), "2027-03-01");
    assert_eq!(d("2027-01-30").somar(180).iso(), "2027-07-29");
    assert_eq!(d("2027-01-20").diferenca(d("2026-12-15")), 36);
    assert_eq!(d("2026-12-15").diferenca(d("2027-01-20")), -36);
    // ida e volta em um ano inteiro
    let inicio = d("2026-01-01");
    for n in 0..365 {
        assert_eq!(inicio.somar(n).diferenca(inicio), n);
    }
}

#[test]
fn demo_valores_conferidos() {
    let demo = nucleo::demo();
    for trecho in [
        "\"destino\":\"Lisboa, Portugal\"",
        "\"dias_ate_partida\":36",
        "\"duracao_dias\":10",
        "\"total_tarefas\":8",
        "\"feitas\":2",
        "\"pendentes\":6",
        "\"progresso_percentual\":25",
        "\"por_status\":{\"feita\":2,\"vencida\":1,\"hoje\":0,\"próxima\":1,\"ok\":4}",
        "\"total_lembretes\":13",
        "\"simulacao_local\":true",
    ] {
        assert!(demo.contains(trecho), "faltou {trecho} em {demo}");
    }
    // determinística
    assert_eq!(demo, nucleo::demo());
}

#[test]
fn prazo_e_status_da_demo() {
    let v = nucleo::parse_viagem(nucleo::DEMO_JSON).unwrap();
    let lista = nucleo::checklist(&v);
    // ordenada por prazo: passaporte (vencida) primeiro, mala por último
    assert_eq!(lista[0].titulo, "Conferir validade do passaporte");
    assert_eq!(lista[0].prazo.iso(), "2026-12-06");
    assert_eq!(nucleo::status_tarefa(lista[0], v.referencia), "vencida");
    assert_eq!(lista.last().unwrap().titulo, "Montar a mala de mão");
    assert_eq!(lista.last().unwrap().prazo.iso(), "2027-01-19");
    let seguro = lista
        .iter()
        .find(|t| t.titulo == "Comprar seguro viagem")
        .unwrap();
    assert_eq!(seguro.prazo.iso(), "2026-12-16");
    assert_eq!(nucleo::status_tarefa(seguro, v.referencia), "próxima");
    let imprimir = lista
        .iter()
        .find(|t| t.titulo == "Imprimir reservas e roteiro")
        .unwrap();
    assert_eq!(imprimir.prazo.iso(), "2027-01-15"); // data explícita
    assert_eq!(nucleo::status_tarefa(imprimir, v.referencia), "ok");
}

#[test]
fn status_hoje_e_limite_proxima() {
    let entrada = r#"{"destino":"X","partida":"2027-01-20","retorno":"2027-01-21",
      "referencia":"2027-01-10","tarefas":[
      {"titulo":"hoje","categoria":"mala","data":"2027-01-10"},
      {"titulo":"em 3 dias","categoria":"mala","data":"2027-01-13"},
      {"titulo":"em 4 dias","categoria":"mala","data":"2027-01-14"},
      {"titulo":"ontem feita","categoria":"mala","data":"2027-01-09","feita":true}]}"#;
    let v = nucleo::parse_viagem(entrada).unwrap();
    let status: Vec<&str> = nucleo::checklist(&v)
        .iter()
        .map(|t| nucleo::status_tarefa(t, v.referencia))
        .collect();
    assert_eq!(status, ["feita", "hoje", "próxima", "ok"]);
}

#[test]
fn lembretes_calculados_e_ordenados() {
    let v = nucleo::parse_viagem(nucleo::DEMO_JSON).unwrap();
    let lista = nucleo::lembretes(&v);
    assert_eq!(lista.len(), 13);
    // primeiro: seguro viagem, 1 dia antes do prazo (o de 7 dias caiu
    // antes da referência e foi descartado)
    assert_eq!(lista[0].data.iso(), "2026-12-15");
    assert_eq!(lista[0].titulo, "Comprar seguro viagem");
    assert_eq!(lista[0].antecedencia_dias, 1);
    assert_eq!(lista[1].data.iso(), "2026-12-16");
    assert_eq!(lista[1].antecedencia_dias, 0);
    // nenhum lembrete de tarefa feita nem anterior à referência
    assert!(lista.iter().all(|l| l.data >= v.referencia));
    assert!(lista
        .iter()
        .all(|l| l.titulo != "Reservar hospedagem em Alfama"));
    // ordenados por data
    assert!(lista.windows(2).all(|j| j[0].data <= j[1].data));
    // último: no dia de montar a mala
    assert_eq!(lista.last().unwrap().data.iso(), "2027-01-19");
    assert_eq!(lista.last().unwrap().titulo, "Montar a mala de mão");
}

#[test]
fn documento_regra_dos_seis_meses() {
    let v = nucleo::parse_viagem(nucleo::DEMO_JSON).unwrap();
    let status: Vec<(&str, &str)> = v
        .documentos
        .iter()
        .map(|doc| (doc.nome.as_str(), nucleo::status_documento(doc, &v)))
        .collect();
    assert_eq!(
        status,
        [
            ("Passaporte", "alerta_6_meses"), // vence 2027-05-10 < 2027-07-29
            ("CNH", "ok"),
            ("Cartão de vacinação", "vencido"),
        ]
    );
    // fronteira: validade exatamente retorno+180 é ok
    let entrada = r#"{"destino":"X","partida":"2027-01-20","retorno":"2027-01-30",
      "referencia":"2026-12-15",
      "documentos":[{"nome":"No limite","validade":"2027-07-29"},
                    {"nome":"Um dia antes","validade":"2027-07-28"}]}"#;
    let v2 = nucleo::parse_viagem(entrada).unwrap();
    assert_eq!(nucleo::status_documento(&v2.documentos[0], &v2), "ok");
    assert_eq!(
        nucleo::status_documento(&v2.documentos[1], &v2),
        "alerta_6_meses"
    );
}

#[test]
fn roteiro_agrupado_e_fora_do_periodo() {
    let v = nucleo::parse_viagem(nucleo::DEMO_JSON).unwrap();
    let grupos = nucleo::roteiro_agrupado(&v);
    assert_eq!(grupos.len(), 6);
    assert_eq!(grupos[0].0.iso(), "2027-01-20");
    assert_eq!(grupos.last().unwrap().0.iso(), "2027-02-02");
    let avisos = nucleo::avisos(&v);
    assert_eq!(avisos.len(), 4); // vencida + 2 documentos + roteiro fora
    assert!(avisos.iter().any(|a| a.contains("tarefa vencida")));
    assert!(avisos.iter().any(|a| a.contains("6 meses")));
    assert!(avisos.iter().any(|a| a.contains("documento vencido")));
    assert!(avisos
        .iter()
        .any(|a| a.contains("fora do período") && a.contains("Douro")));
    let saida = nucleo::roteiro_saida_json(nucleo::DEMO_JSON).unwrap();
    assert!(saida.contains("\"total_itens\":6"), "{saida}");
    assert!(saida.contains("\"fora_do_periodo\":true"), "{saida}");
}

#[test]
fn progresso_e_resumo_por_categoria() {
    let v = nucleo::parse_viagem(nucleo::DEMO_JSON).unwrap();
    assert_eq!(nucleo::progresso_percentual(&v), 25);
    let demo = nucleo::demo();
    assert!(demo.contains("\"categoria\":\"documento\",\"total\":2,\"feitas\":0"));
    assert!(demo.contains("\"categoria\":\"saude\",\"total\":2,\"feitas\":1"));
    assert!(demo.contains("\"categoria\":\"check-in\",\"total\":1,\"feitas\":0"));
    // sem tarefas: 100%
    let vazia = nucleo::parse_viagem(
        r#"{"destino":"X","partida":"2027-01-20","retorno":"2027-01-21"}"#,
    )
    .unwrap();
    assert_eq!(nucleo::progresso_percentual(&vazia), 100);
}

#[test]
fn json_generico_e_escapes() {
    let v = json::parse(
        r#"{"a":[1,-2.5e2,true,false,null,"oi \"mundo\"\nç"],"b":{"c":"\uD83D\uDE00"}}"#,
    )
    .unwrap();
    let lista = v.get("a").unwrap().lista().unwrap();
    assert_eq!(lista[0], json::Valor::Numero(1.0));
    assert_eq!(lista[1], json::Valor::Numero(-250.0));
    assert_eq!(lista[2], json::Valor::Bool(true));
    assert_eq!(lista[4], json::Valor::Nulo);
    assert_eq!(
        lista[5],
        json::Valor::Texto("oi \"mundo\"\nç".to_string())
    );
    assert_eq!(
        v.get("b").unwrap().get("c").unwrap().texto(),
        Some("😀") // par de substituição \uD83D\uDE00
    );
    // ida e volta
    assert_eq!(json::parse(&json::serializar(&v)).unwrap(), v);
    assert_eq!(json::texto("a\"b\\c\nd"), "\"a\\\"b\\\\c\\nd\"");
    assert!(json::parse("{").is_err());
    assert!(json::parse("[1,]").is_err());
    assert!(json::parse("{} lixo").is_err());
    assert!(json::parse("\"sem fechar").is_err());
}

#[test]
fn erros_de_entrada() {
    assert!(nucleo::preparar_json("não é json").is_err());
    assert!(nucleo::preparar_json("[]").is_err());
    assert!(nucleo::preparar_json(r#"{"partida":"2027-01-20"}"#).is_err()); // sem destino
    let retorno_antes = r#"{"destino":"X","partida":"2027-01-20","retorno":"2027-01-19"}"#;
    assert!(nucleo::preparar_json(retorno_antes)
        .unwrap_err()
        .contains("retorno antes"));
    let categoria_ruim = r#"{"destino":"X","partida":"2027-01-20","retorno":"2027-01-21",
      "tarefas":[{"titulo":"t","categoria":"fax","dias_antes":1}]}"#;
    assert!(nucleo::preparar_json(categoria_ruim)
        .unwrap_err()
        .contains("categoria desconhecida"));
    let os_dois = r#"{"destino":"X","partida":"2027-01-20","retorno":"2027-01-21",
      "tarefas":[{"titulo":"t","categoria":"mala","dias_antes":1,"data":"2027-01-19"}]}"#;
    assert!(nucleo::preparar_json(os_dois).unwrap_err().contains("OU"));
    let nenhum = r#"{"destino":"X","partida":"2027-01-20","retorno":"2027-01-21",
      "tarefas":[{"titulo":"t","categoria":"mala"}]}"#;
    assert!(nucleo::preparar_json(nenhum).is_err());
    let data_ruim = r#"{"destino":"X","partida":"2027-02-29","retorno":"2027-03-01"}"#;
    assert!(nucleo::preparar_json(data_ruim).is_err());
}

#[test]
fn grafico_deterministico_com_valores() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("8 tarefas"), "{g}");
    assert!(g.contains("25% prontas"), "{g}");
    assert!(g.contains("36 dias até a partida"), "{g}");
    assert!(g.contains("13 lembretes"), "{g}");
}

// ------------------------------------------------------------ servidor

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn pedir(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let porta = 16910u16;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara691"))
        .args(["serve", "--porta", &porta.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let _servidor = Servidor(filho);
    // espera o servidor abrir (sem flakiness: tenta por até ~5s)
    let mut health = String::new();
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            health = pedir(
                porta,
                "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            );
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(health.contains("200 OK"), "{health}");
    assert!(
        health.contains("{\"ok\":true,\"agente\":\"ara691\",\"porta\":16910}"),
        "{health}"
    );

    let demo = pedir(
        porta,
        "GET /api/demo HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert!(demo.contains("\"dias_ate_partida\":36"), "{demo}");

    let corpo = nucleo::DEMO_JSON;
    let post = pedir(
        porta,
        &format!(
            "POST /api/preparar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
            corpo.len()
        ),
    );
    assert!(post.contains("200 OK"), "{post}");
    assert!(post.contains("\"progresso_percentual\":25"), "{post}");

    let ruim = pedir(
        porta,
        "POST /api/preparar HTTP/1.1\r\nHost: x\r\nContent-Length: 4\r\nConnection: close\r\n\r\n{ops",
    );
    assert!(ruim.contains("400 Bad Request"), "{ruim}");
    assert!(ruim.contains("\"erro\""), "{ruim}");

    let pagina = pedir(
        porta,
        "GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert!(pagina.contains("200 OK"), "{pagina}");
    assert!(pagina.contains("Automações de Viagem"), "{pagina}");
    assert!(pagina.contains("KYOTO"), "{pagina}"); // adesivo da mala
    assert!(pagina.contains("/api/preparar"), "{pagina}");

    let nao_existe = pedir(
        porta,
        "GET /nada HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert!(nao_existe.contains("404 Not Found"), "{nao_existe}");
}
