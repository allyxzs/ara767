# ARA 767 — Rollback Automático

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo ARA 767">

**Deploy ruim desfeito sozinho — quando o velame principal rasga, a corda reserva já está puxada.**

O ARA 767 vigia as métricas pós-deploy (taxa de erro, p95 e saturação) janela a janela e decide, sem hesitação e sem sair da sua máquina: **rollback**, **observar** ou **manter**. Se os limites estourarem de forma sustentada — ou de forma catastrófica de uma vez — ele puxa a corda: aponta o minuto do disparo, estima o impacto, projeta os próximos 30 minutos com e sem rollback e entrega o plano de retorno passo a passo, pronto para executar.

![print do paraquedas reserva](assets/print.png)

## Como o gatilho funciona

| Regra | O que acontece |
|---|---|
| Violação | erro % acima do limite, p95 acima do limite ou saturação acima do limite numa janela |
| Disparo sustentado | N janelas violadas **consecutivas** (padrão 3) disparam o rollback |
| Disparo imediato | erro catastrófico (≥ 5× o limite e ≥ 10%) numa única janela não espera a sequência |
| Tráfego insuficiente | janela com requisições abaixo do mínimo **não conta nem zera** a sequência — pouco tráfego não prova nada, para nenhum dos lados |
| Janela boa | uma janela limpa com tráfego suficiente zera a sequência |
| Observar | a última janela viola, mas a sequência ainda não fechou o gatilho |

O relatório traz ainda: requisições na sequência que disparou, erros acima do baseline, projeção de erros dos próximos 30 minutos sem rollback (ritmo atual) e com rollback (queda linear até o baseline durante o plano) e o plano de retorno em 7 passos — com passo de dados próprio quando `migracao_irreversivel` é `true` (não reverter schema; desligar a feature flag).

## Exemplo real (demo)

`./bin/ara767 demo` avalia `exemplo/deploy.json`: o checkout 2.4.0 degrada janela a janela e a corda é puxada no minuto 20.

```text
ARA 767 · Rollback Automático — salto de demonstração
Deploy checkout 2.4.0 (anterior 2.3.1): decisão ROLLBACK
Motivo: 3 janelas consecutivas violando limites (desde o minuto 10,0): erro 7,74% > 2,00%; p95 1180,0 ms > 800,0 ms
Gatilho disparou no minuto 20,0 pós-deploy
Janelas (min · requisições · erro% · p95 ms · saturação% · violações):
    0,0 ·   1200 · 0,83% · 430,0 · 58,0% · —
    5,0 ·   1250 · 1,12% · 460,0 · 60,0% · —
   10,0 ·   1300 · 2,38% · 620,0 · 66,0% · erro 2,38% > 2,00% (sequência 1)
   15,0 ·   1280 · 4,53% · 910,0 · 74,0% · erro 4,53% > 2,00%; p95 910,0 ms > 800,0 ms (sequência 2)
   20,0 ·   1240 · 7,74% · 1180,0 · 83,0% · erro 7,74% > 2,00%; p95 1180,0 ms > 800,0 ms (sequência 3)
   25,0 ·   1190 · 10,17% · 1320,0 · 89,0% · erro 10,17% > 2,00%; p95 1320,0 ms > 800,0 ms; saturação 89,0% > 85,0% (sequência 4)
Impacto até o disparo: 3820 requisições na sequência, 150,6 erros acima do baseline
Projeção 30 min: 726,0 erros sem rollback · 262,8 erros com rollback (plano de 18,0 min)
Plano de rollback (pronto para puxar a corda):
  1. Congelar o deploy (1,0 min) — pausar pipelines e impedir novos rollouts de checkout 2.4.0
  2. Drenar o tráfego da versão nova (2,0 min) — tirar as instâncias novas do balanceador e esperar as requisições em voo terminarem
  3. Restaurar a versão 2.3.1 (4,0 min) — republicar o artefato anterior de checkout (imagem/artefato já assinado)
  4. Reverter migração e configuração (3,0 min) — rodar a migração reversa e restaurar as configurações da versão anterior
  5. Smoke tests na versão restaurada (2,0 min) — saúde, login e o fluxo crítico do serviço respondendo dentro do baseline
  6. Reabrir o tráfego aos poucos (5,0 min) — 10% → 50% → 100% conferindo erro e p95 a cada degrau
  7. Registrar o incidente (1,0 min) — linha do tempo, gatilho que disparou e ação corretiva antes de tentar o deploy de novo
```

![gráfico da queda do deploy](assets/grafico.svg)

## Formato do arquivo de deploy

```json
{"servico": "checkout", "versao_nova": "2.4.0", "versao_anterior": "2.3.1",
 "baseline_erro_pct": 0.9, "migracao_irreversivel": false,
 "limites": {"erro_pct_max": 2.0, "p95_ms_max": 800, "saturacao_pct_max": 85,
             "janelas_para_disparar": 3, "min_requisicoes": 500},
 "janelas": [{"min": 0, "requisicoes": 1200, "erros": 10, "p95_ms": 430, "saturacao_pct": 58}]}
```

Só `janelas` é obrigatório; o resto ganha padrões sensatos.

## Como rodar (CLI)

Requer Rust (cargo). Só biblioteca padrão — nenhuma crate externa é baixada. O lançador compila na primeira chamada.

```bash
./bin/ara767 demo                            # salto de demonstração determinístico
./bin/ara767 avaliar exemplo/deploy.json     # exit 2 se a decisão for rollback
./bin/ara767 avaliar meu-deploy.json --json  # relatório em JSON (CI/scripts)
./bin/ara767 grafico assets/grafico.svg      # regenera o gráfico (determinístico)
./bin/ara767 serve                           # interface web local
./bin/ara767 --version
```

## Interface web

`./bin/ara767 serve` abre o **paraquedista em queda** em <http://127.0.0.1:7670>: velame principal rasgado, altímetro de erro, diário de bordo com o JSON do deploy e o **botão de emergência sob a cúpula de vidro**. Aperte “PUXAR A CORDA RESERVA”: se a decisão for rollback, a copa laranja abre sobre o saltador e o plano de retorno aparece no diário.

API JSON (só localhost):

- `GET /api/health` → `{"ok":true,"agente":"ara767","nome":"Rollback Automático","porta":7670}`
- `GET /api/demo` → relatório da demo
- `POST /api/avaliar` com o JSON do deploy → relatório completo

## Testes

```bash
make test    # cargo test (gatilho, sequência, catástrofe, plano, parser, rotas)
make check   # testes + gráfico byte a byte + demo
```

## Privacidade

Tudo roda localmente: sem rede externa, sem CDN, sem telemetria, sem dependências além da stdlib do Rust. O servidor escuta só em `127.0.0.1:7670`. As métricas do seu deploy nunca saem da sua máquina — e o ARA 767 **decide e planeja**; quem executa o rollback no seu ambiente é a sua automação, com o plano que ele entrega.

## Licença

MIT © 2026 allyxzs. Família ARA 7xx — Engenharia & Qualidade.
