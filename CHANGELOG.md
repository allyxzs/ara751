# Changelog

## 1.0.0 — 2026-12-16

- Lançamento inicial do ARA 751 · Qualidade de Testes (família 7xx,
  Engenharia & Qualidade).
- Boletim da suíte em Rust (só stdlib, nenhuma crate externa, parser JSON
  próprio): nota por teste com rótulos (fraco, sem-assert, lento,
  muito-lento, redundante, instável, baixa-cobertura, nome-genérico),
  nota por disciplina (Assertividade, Velocidade pelo p95, Unicidade,
  Cobertura de ramos, Estabilidade com flaky pesando o dobro), média
  final, conceito A–E e carimbo APROVADO / RECUPERAÇÃO / REPROVADO.
- Redundância por assinatura de comportamento normalizada, com economia
  em ms por grupo e economia potencial total da suíte.
- Recomendações acionáveis geradas dos dados: fortalecer testes sem
  assert, fundir cópias, acelerar muito lentos, quarentena de flaky,
  cobrir ramos esquecidos e renomear testes genéricos.
- CLI: `demo`, `analisar <suite.json> [--json]`, `grafico`, `serve`,
  `--version`, `--help`. `analisar` sai com código 1 se o carimbo for
  REPROVADO.
- Interface web-objeto: boletim escolar pautado sobre a carteira, notas
  à caneta azul/laranja/vermelha e carimbo torto, em
  http://127.0.0.1:7510/ (HTML/CSS/JS inline, sem CDN), com campo para
  colar o JSON da suíte e relançar as notas.
- API JSON local: `GET /api/health`, `GET /api/demo`, `POST /api/analisar`.
- `assets/grafico.svg` gerado pelo próprio código, determinístico.
