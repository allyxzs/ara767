# Changelog

## 1.0.0 — 2026-12-16

- Lançamento inicial do ARA 767 · Rollback Automático (família 7xx,
  Engenharia & Qualidade).
- Monitor pós-deploy local em Rust (só stdlib, nenhuma crate externa, parser
  JSON próprio): taxa de erro, p95 e saturação janela a janela contra
  limites configuráveis.
- Gatilhos: N janelas violadas consecutivas (janela com tráfego insuficiente
  não conta nem zera a sequência) ou erro catastrófico (≥ 5× o limite e
  ≥ 10%) numa única janela. Decisão: rollback / observar / manter.
- Impacto estimado (requisições na sequência, erros acima do baseline),
  projeção de erros dos próximos 30 minutos com e sem rollback e plano de
  retorno passo a passo — com passo de dados próprio quando a migração é
  irreversível.
- CLI: `demo`, `avaliar <deploy.json> [--json]` (exit 2 em rollback),
  `grafico`, `serve`, `--version`, `--help`.
- Interface web-objeto: paraquedista em queda com velame principal rasgado,
  corda do paraquedas reserva e botão de emergência sob cúpula de vidro em
  http://127.0.0.1:7670/ (HTML/CSS/JS inline, sem CDN).
- API JSON local: `GET /api/health`, `GET /api/demo`, `POST /api/avaliar`.
- `assets/grafico.svg` gerado pelo próprio código, determinístico.
