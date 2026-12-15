//! ARA 691 — Automações de Viagem (CLI + servidor local 127.0.0.1:6910).
//! Prepara check-in, documentos e roteiro localmente; nada é reservado.

use ara691::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 691 Automações de Viagem — check-in, documentos e roteiro preparados
no automático (família ARA 6xx). Preparação local: nada é reservado,
comprado ou enviado; confira regras oficiais de documentos e visto.

Uso: ara691 <comando> [opções]

Comandos:
  demo                          demonstração offline (Lisboa fictícia,
                                referência fixa 2026-12-15)
  preparar ARQUIVO.json         checklist, lembretes, documentos e
                                roteiro da viagem (JSON)
  lembretes ARQUIVO.json        só os lembretes calculados (JSON)
  roteiro ARQUIVO.json          só o roteiro agrupado por dia (JSON)
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             interface web em 127.0.0.1:6910
  --version / --help

Entrada: JSON com destino, partida, retorno, referencia (opcional),
tarefas [{titulo, categoria, dias_antes|data, feita}],
documentos [{nome, validade}], roteiro [{data, titulo, local}].
Veja exemplo/viagem.json. Demo, testes e CI são 100% offline.
";

fn ler_arquivo(caminho: &str) -> Result<String, String> {
    std::fs::read_to_string(caminho).map_err(|e| format!("não li {caminho}: {e}"))
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

/// Lê o pedido inteiro (cabeçalho + corpo pelo Content-Length).
fn ler_pedido(fluxo: &mut TcpStream) -> String {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 16384];
    let mut cabecalho_fim: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match fluxo.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => dados.extend_from_slice(&buf[..n]),
            Err(_) => break,
        }
        if cabecalho_fim.is_none() {
            if let Some(pos) = dados.windows(4).position(|j| j == b"\r\n\r\n") {
                cabecalho_fim = Some(pos + 4);
                let cabecalho = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cabecalho.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = cabecalho_fim {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
        if dados.len() > 1_048_576 {
            break;
        }
    }
    String::from_utf8_lossy(&dados).to_string()
}

fn atender(mut fluxo: TcpStream, porta: u16) {
    let pedido = ler_pedido(&mut fluxo);
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    let caminho = caminho.split('?').next().unwrap_or("");
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara691\",\"porta\":{porta}}}"),
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo(),
        ),
        ("POST", "/api/preparar") => match nucleo::preparar_json(&corpo) {
            Ok(saida) => responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &saida,
            ),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", json::texto(&e)),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não abri 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 691 Automações de Viagem em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo, porta));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara691 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::demo());
            Ok(())
        }
        "preparar" | "lembretes" | "roteiro" => {
            let caminho = resto.first().ok_or("informe o arquivo .json da viagem")?;
            let entrada = ler_arquivo(caminho)?;
            let saida = match comando {
                "preparar" => nucleo::preparar_json(&entrada)?,
                "lembretes" => nucleo::lembretes_json(&entrada)?,
                _ => nucleo::roteiro_saida_json(&entrada)?,
            };
            println!("{saida}");
            Ok(())
        }
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico em {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = match opcao(resto, "--porta") {
                Some(p) => p
                    .parse()
                    .map_err(|_| format!("porta inválida: {p}"))?,
                None => 6910,
            };
            servir(porta)
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}
