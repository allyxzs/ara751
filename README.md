# ARA 751 · Qualidade de Testes

![Demonstração do ARA 751: as notas das disciplinas são lançadas linha a linha no boletim pautado e o carimbo RECUPERAÇÃO desce torto sobre a média final](assets/demo.gif)

<img src="assets/logo.svg" alt="Logo do ARA 751: folha de boletim pautada com notas à caneta azul, laranja e vermelha e carimbo torto" width="96">

> **Testes fracos, lentos e redundantes, expostos à caneta vermelha — com média, conceito e carimbo.**

O ARA 751 é um avaliador de qualidade de suítes de teste **100% local**, em
Rust (só a biblioteca padrão, nenhuma crate externa). Você descreve a suíte
em JSON — nome, duração, número de asserts, ramos cobertos, flakiness e
assinatura de comportamento de cada teste — e ele lança o **boletim**:
nota por teste, nota por disciplina, média final com carimbo
**APROVADO / RECUPERAÇÃO / REPROVADO**, os testes expostos do pior para o
melhor e recomendações acionáveis com a economia potencial em ms. Nada sai
da sua máquina: sem nuvem, sem conta, sem telemetria.

## As disciplinas do boletim

| Disciplina | O que mede | Fórmula da nota (0–10) |
|---|---|---|
| **Assertividade** | testes que realmente conferem algo | `10 × (0,7 × fração com 2+ asserts + 0,3 × min(média de asserts ÷ 5, 1))` |
| **Velocidade** | a cauda lenta da suíte | `10 − 2,5 × log₁₀(p95 ÷ 100 ms)` (p95 ≤ 100 ms tira 10) |
| **Unicidade** | cópias redundantes | `10 × (1 − redundantes ÷ total)` |
| **Cobertura** | ramos exercitados | `10 × ramos cobertos ÷ ramos total` |
| **Estabilidade** | testes instáveis (flaky) | `10 × (1 − 2 × fração flaky)` — flaky pesa o dobro |

A **nota final** é a média das cinco disciplinas. Carimbo: **APROVADO** a
partir de 7,0, **RECUPERAÇÃO** de 5,0 a 6,9, **REPROVADO** abaixo de 5,0.
Conceitos: A ≥ 9, B ≥ 7, C ≥ 5, D ≥ 3, E abaixo disso.

## A nota de cada teste

Cada teste começa com 10 e perde pontos, com rótulos que explicam o porquê:

| Desconto | Rótulo | Motivo |
|---|---|---|
| −5,0 | `sem-assert`, `fraco` | nenhum assert: só prova que o código não explode |
| −2,5 | `fraco` | um único assert |
| −1,0 | — | só dois asserts |
| −3,0 | `muito-lento`, `lento` | duração acima de 2.000 ms |
| −1,5 | `lento` | duração acima de 500 ms |
| −0,5 | — | duração acima de 200 ms |
| −3,0 | `instavel` | marcado como flaky |
| −2,0 | `redundante` | cópia além da primeira da mesma assinatura |
| −1,5 | `baixa-cobertura` | menos de 40% dos ramos |
| −0,5 | — | menos de 70% dos ramos |
| −1,0 | `nome-generico` | nome curto ou do tipo `teste1` |

Testes com a mesma **assinatura** normalizada (minúsculas, sem pontuação)
formam um grupo redundante: a primeira ocorrência fica, as cópias são
expostas — e a recomendação sugere fundir o grupo num teste parametrizado,
com a economia em ms por execução. A **economia potencial total** soma as
cópias redundantes e o excesso dos muito lentos acima de 500 ms.

## A demo: a suíte "loja-virtual" em recuperação

A suíte fictícia embutida ([`exemplo/suite.json`](exemplo/suite.json), data
de referência fixa 2026-12-16) tem 16 testes: três sem nenhum assert, um
`teste1`, três cópias do mesmo cálculo de frete, um relatório de 5,4 s e
dois flaky. Saída real de `./bin/ara751 demo`:

```text
ARA 751 · Qualidade de Testes — boletim de demonstração
Boletim da suíte "loja-virtual" (exemplo/suite.json (embutida))
Data de referência: 2026-12-16 · 16 testes · duração total 16.015 ms (média 1.001 ms, p95 5.400 ms)
Asserts: 48 no total (média 3,0 por teste) · 3 sem assert · 5 fracos (0–1 assert)
Lentos: 7 (3 muito lentos) · redundantes: 2 · instáveis: 2 · cobertura de ramos: 62,1%

Disciplinas:
  Assertividade   6,6 (C) — 11 de 16 testes com 2+ asserts; média de 3,0 por teste
  Velocidade      5,7 (C) — p95 de 5.400 ms; 7 lento(s), 3 muito lento(s)
  Unicidade       8,8 (B) — 2 cópia(s) redundante(s) em 1 grupo(s)
  Cobertura       6,2 (C) — 62,1% dos ramos (236/380)
  Estabilidade    7,5 (B) — 2 teste(s) instável(is) (flaky)

Nota final: 6,9/10 (conceito C) — RECUPERAÇÃO

Testes expostos (nota abaixo de 7, do pior para o melhor):
  0,0 (E) envia_email_confirmacao                    3.200 ms · 0 assert(s) · sem-assert, fraco, muito-lento, lento, instavel, baixa-cobertura
  2,5 (E) teste1                                     12 ms · 0 assert(s) · sem-assert, fraco, baixa-cobertura, nome-generico
  4,0 (D) relatorio_mensal_gera_pdf                  5.400 ms · 1 assert(s) · fraco, muito-lento, lento
  4,5 (D) checkout_cartao_recusado                   1.800 ms · 1 assert(s) · fraco, lento, baixa-cobertura
  4,5 (D) estoque_baixa_apos_venda                   120 ms · 0 assert(s) · sem-assert, fraco
  5,5 (C) checkout_com_cartao_aprovado               2.400 ms · 2 assert(s) · muito-lento, lento
  6,0 (C) frete_gratis_acima_de_200                  760 ms · 4 assert(s) · lento, redundante
  6,5 (C) calcula_frete_regiao_sul                   845 ms · 5 assert(s) · lento, redundante
  6,5 (C) login_bloqueia_apos_5_tentativas           210 ms · 4 assert(s) · instavel

Recomendações da professora:
  1. Fortalecer 3 teste(s) sem nenhum assert (envia_email_confirmacao, teste1, estoque_baixa_apos_venda): hoje eles só provam que o código não explode — adicione asserts sobre o resultado esperado.
  2. Reforçar 2 teste(s) com um único assert (checkout_cartao_recusado, relatorio_mensal_gera_pdf): cubra também o caminho de erro e o caso de borda.
  3. Fundir os 3 testes da assinatura "frete tabela cep" (calcula_frete_por_cep, frete_gratis_acima_de_200, calcula_frete_regiao_sul) em um só parametrizado: economiza 1.605 ms por execução.
  4. Acelerar 3 teste(s) muito lento(s) (relatorio_mensal_gera_pdf (5.400 ms), envia_email_confirmacao (3.200 ms), checkout_com_cartao_aprovado (2.400 ms)): troque rede/banco reais por dublês, paralelize ou mova para a suíte noturna.
  5. Colocar 2 teste(s) instável(is) em quarentena até corrigir a causa (envia_email_confirmacao, login_bloqueia_apos_5_tentativas): flaky ensina a equipe a ignorar o CI.
  6. Cobrir os ramos esquecidos de 3 teste(s) abaixo de 40% (teste1 (20,0%), checkout_cartao_recusado (25,0%), envia_email_confirmacao (27,8%)): provavelmente faltam os caminhos de erro.
  7. Renomear 1 teste(s) com nome genérico (teste1): o nome deve dizer o comportamento e o resultado esperado.
  8. Economia potencial total: 11.105 ms por execução (69,3% da suíte), somando cópias redundantes e o excesso dos muito lentos.
```

![Print do boletim da demo: folha pautada sobre a carteira escolar, notas das cinco disciplinas e carimbo RECUPERAÇÃO](assets/print.png)

![Gráfico SVG gerado pelo próprio código: o boletim da demo com barras de nota e carimbo](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (`cargo`) — nenhuma crate externa é baixada.

```sh
make demo        # boletim da suíte de demonstração embutida
make analisar    # lança as notas de exemplo/suite.json
make serve       # boletim interativo em http://127.0.0.1:7510/
make test        # testes de integração
make check       # testes + gráfico conferido byte a byte
```

Ou direto pelo lançador:

```sh
./bin/ara751 demo
./bin/ara751 analisar exemplo/suite.json
./bin/ara751 analisar minha-suite.json --json
./bin/ara751 grafico assets/grafico.svg
./bin/ara751 serve          # http://127.0.0.1:7510/
./bin/ara751 --version
```

`analisar` sai com código **1** se o carimbo for REPROVADO — dá para usar
como portão no CI local: suíte reprovada não passa de ano.

## Formato da suíte

```json
{
  "suite": "loja-virtual",
  "data_referencia": "2026-12-16",
  "testes": [
    {"nome": "soma_itens_do_carrinho", "arquivo": "tests/carrinho.rs",
     "duracao_ms": 42, "asserts": 5, "ramos_cobertos": 18, "ramos_total": 20,
     "flaky": false, "assinatura": "carrinho soma itens"}
  ]
}
```

Só `nome` é obrigatório por teste; os demais campos assumem zero/`false`.
A `assinatura` descreve o comportamento exercitado — testes com a mesma
assinatura são tratados como cópias redundantes. Sem assinatura, o nome do
teste é usado. Os números podem vir do seu runner (duração), de um contador
de asserts e da ferramenta de cobertura que você já usa; o ARA 751 só lança
as notas, não executa a suíte.

## Interface web e API

`serve` sobe o boletim interativo em **http://127.0.0.1:7510/**: folha
pautada sobre a carteira, notas à caneta azul/laranja/vermelha, carimbo
torto, testes expostos com etiquetas e um campo para colar o JSON da sua
suíte e relançar as notas na hora. HTML/CSS/JS inline, sem CDN.

| Rota | O que devolve |
|---|---|
| `GET /` | a página do boletim |
| `GET /api/health` | `{"ok":true,"agente":"ara751","porta":7510}` |
| `GET /api/demo` | boletim da demo em JSON |
| `POST /api/analisar` | boletim da suíte enviada (JSON puro ou `{"json": "..."}`) |

## Estrutura

```text
src/nucleo.rs    notas, disciplinas, redundância, recomendações, relatório
src/json.rs      parser JSON próprio (stdlib) + serialização do boletim
src/grafico.rs   grafico.svg do boletim, determinístico byte a byte
src/web.rs       servidor 127.0.0.1:7510 e a página-objeto (boletim pautado)
src/exemplo.rs   suíte de demonstração embutida
src/main.rs      CLI: demo, analisar, grafico, serve, --version, --help
tests/           testes de integração (núcleo, JSON, rotas, CLI)
exemplo/         suite.json fictícia da demo
tools/           make_assets.py (print.png e demo.gif com PIL)
assets/          logo.svg, print.png, demo.gif, grafico.svg
```

## Privacidade

Tudo roda na sua máquina: o servidor escuta apenas em `127.0.0.1`, não há
rede externa, contas, CDN nem telemetria. O JSON da sua suíte nunca sai
daqui. Nota não é destino: é conversa para a próxima refatoração — os
limiares (500 ms, 2.000 ms, pesos das disciplinas) são uma régua opinativa
e transparente, documentada acima, não um veredito sobre a sua equipe.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
