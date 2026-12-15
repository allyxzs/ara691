# ARA 691 · Automações de Viagem

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="Mala de viagem com adesivos de destinos">

**Check-in, documentos e roteiro preparados no automático** — família ARA 6xx
(Automação & Integrações), em Rust só com a biblioteca padrão, zero crates.

Você descreve a viagem num JSON local e o ARA 691 monta a mala: checklist
com prazos e status, lembretes calculados, alerta de validade dos
documentos e roteiro agrupado por dia. Tudo roda na sua máquina
(`127.0.0.1:6910`), sem rede externa, sem CDN, sem telemetria.

> **Ressalva honesta:** o ARA 691 prepara e lembra — **não reserva, não
> compra e não faz check-in de verdade**. O alerta dos 6 meses é um aviso
> para conferir, não uma garantia: confira sempre as regras oficiais de
> documentos e visto do destino.

## O que ele faz

- **Checklist com prazos** — cada tarefa tem `dias_antes` da partida ou uma
  `data` explícita; o status sai calculado: `feita`, `vencida`, `hoje`,
  `próxima` (≤ 3 dias) ou `ok`. Lista ordenada por prazo, com progresso %
  e resumo por categoria e por status.
- **Lembretes calculados** — para cada tarefa pendente: 7 dias antes,
  1 dia antes e no dia do prazo (só os que ainda não passaram da data de
  referência), ordenados por data.
- **Documentos sob vigilância** — alerta se a validade for menor que
  retorno + 180 dias (a conhecida "regra dos 6 meses" que muitos destinos
  aplicam ao passaporte) e aviso separado se já estiver vencido.
- **Roteiro agrupado por dia** — ordenado, com aviso quando um item cai
  fora do período partida–retorno.
- **Datas civis próprias** — parse `AAAA-MM-DD` validado (incl. ano
  bissexto), somar dias e diferença, sem depender de crate nenhuma.
  O parser JSON também é próprio e genérico (objetos, arrays, strings
  com escapes, números, bool, null).

## Formato de entrada

Veja [`exemplo/viagem.json`](exemplo/viagem.json) (o mesmo da demo):

```json
{
  "destino": "Lisboa, Portugal",
  "partida": "2027-01-20",
  "retorno": "2027-01-30",
  "referencia": "2026-12-15",
  "tarefas": [
    {"titulo": "Comprar seguro viagem", "categoria": "saude",
     "dias_antes": 35, "feita": false},
    {"titulo": "Imprimir reservas e roteiro", "categoria": "documento",
     "data": "2027-01-15", "feita": false}
  ],
  "documentos": [
    {"nome": "Passaporte", "validade": "2027-05-10"}
  ],
  "roteiro": [
    {"data": "2027-01-21", "titulo": "Castelo de São Jorge", "local": "Alfama"}
  ]
}
```

- `referencia` é o "hoje" do cálculo (opcional; sem ela, usa a partida) —
  é o que torna a demo e os testes determinísticos.
- Categorias de tarefa: `documento`, `check-in`, `reserva`, `mala`,
  `saude`, `dinheiro`. Cada tarefa usa `dias_antes` **ou** `data`.

## Exemplo conferido (demo)

Demo determinística e offline: Lisboa fictícia, referência fixa
**2026-12-15**, partida 2027-01-20, retorno 2027-01-30.

```console
$ ./bin/ara691 demo
{"agente":"ara691","simulacao_local":true,"nota":"preparação local: ...",
 "destino":"Lisboa, Portugal","partida":"2027-01-20","retorno":"2027-01-30",
 "referencia":"2026-12-15","dias_ate_partida":36,"duracao_dias":10,
 "total_tarefas":8,"feitas":2,"pendentes":6,"progresso_percentual":25,
 "por_status":{"feita":2,"vencida":1,"hoje":0,"próxima":1,"ok":4}, ...}
```

Valores reais da demo (rodados e conferidos):

| Item | Valor |
|---|---|
| Dias até a partida | **36** (2026-12-15 → 2027-01-20) |
| Duração (retorno − partida) | **10 dias** |
| Tarefas | **8** no total, **2 feitas**, 6 pendentes → **25%** prontas |
| Por status | feita 2 · vencida 1 · hoje 0 · próxima 1 · ok 4 |
| Lembretes calculados | **13** (primeiro: 2026-12-15, comprar seguro viagem) |
| Documentos | Passaporte `alerta_6_meses`, CNH `ok`, cartão de vacinação `vencido` |
| Roteiro | 6 itens em 6 dias, 1 fora do período |

Avisos gerados pela demo:

```text
tarefa vencida: Conferir validade do passaporte (prazo 2026-12-06, 9 dia(s) atrás)
documento com alerta dos 6 meses: Passaporte vence em 2027-05-10 — muitos destinos
  pedem validade de pelo menos 6 meses após o retorno (2027-07-29); confira a
  regra oficial do destino
documento vencido: Cartão de vacinação (validade 2026-12-01)
roteiro fora do período da viagem: Passeio de barco no Douro em 2027-02-02
  (viagem de 2027-01-20 a 2027-01-30)
```

![print da interface](assets/print.png)

![gráfico gerado pelo próprio agente](assets/grafico.svg)

A interface é a própria mala: couro, cintas, fechos e cantoneiras de
latão, adesivos ovais e redondos rotacionados (KYOTO, REYKJAVÍK,
MARRAKESH, CUSCO, HANOI e o adesivo grande do próximo destino), a lista
de papel colada com fita, a etiqueta de bagagem pendurada com o resumo e
cartões de embarque picotados para lembretes e roteiro.

## Como rodar

Requer Rust (cargo). Nenhuma crate externa é baixada.

```console
./bin/ara691 demo                          # demonstração offline
./bin/ara691 preparar exemplo/viagem.json  # relatório completo (JSON)
./bin/ara691 lembretes exemplo/viagem.json # só os lembretes (JSON)
./bin/ara691 roteiro exemplo/viagem.json   # só o roteiro por dia (JSON)
./bin/ara691 grafico                       # regenera assets/grafico.svg
./bin/ara691 serve                         # http://127.0.0.1:6910
./bin/ara691 --version
```

Ou via Makefile: `make build|test|demo|grafico|serve|assets|check|clean`.

Na página, cole o JSON da sua viagem no "formulário de alfândega" e
aperte **Fechar a mala e preparar** — a mala se reorganiza com os seus
dados, sem nada sair da máquina.

## API local

| Rota | Resposta |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara691","porta":6910}` |
| `GET /api/demo` | relatório completo da demo (JSON) |
| `POST /api/preparar` | corpo = JSON da viagem → relatório; erro de entrada → `400 {"erro": "..."}` |
| qualquer outra | `404 {"erro":"rota não encontrada"}` |

## Testes

```console
cargo test   # ou: make check (testes + gráfico byte a byte + comandos no exemplo)
```

13 testes de integração cobrindo: datas (bissexto, somar, diferença,
validação), prazos e status (incl. fronteiras de hoje/próxima), lembretes
(antecedências, descarte dos passados, ordenação), regra dos 6 meses
(incl. a fronteira exata retorno+180), roteiro fora do período, progresso
e resumo por categoria, valores e determinismo da demo, gráfico
determinístico, parser JSON genérico com escapes e par de substituição
`\uXXXX`, erros de entrada e o servidor de verdade (health, demo, POST,
400, 404 e a página) subindo o binário numa porta alta.

## Privacidade

Local e privado por construção: o servidor escuta só em `127.0.0.1`,
não há chamadas de rede, CDN, telemetria nem contas. Os dados da viagem
ficam no arquivo JSON que você apontar. Preparação local rotulada
(`"simulacao_local":true` na saída): nada é reservado, comprado ou enviado.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
