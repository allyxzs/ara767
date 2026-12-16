//! Testes de integração do ARA 767: núcleo do gatilho, demo determinística,
//! gráfico, parser JSON e o roteador web (sem socket).

use ara767::exemplo::{relatorio_demo, DEPLOY_DEMO};
use ara767::grafico::grafico_svg;
use ara767::json::{analisar_json, relatorio_json, Valor};
use ara767::nucleo::{avaliar, ler_entrada, relatorio_texto};
use ara767::web::{pagina, rotear};

fn avaliar_json(texto: &str) -> ara767::nucleo::Relatorio {
    let v = analisar_json(texto).expect("JSON válido");
    avaliar(&ler_entrada(&v).expect("entrada válida"))
}

fn deploy(janelas: &str) -> String {
    format!(
        r#"{{"servico":"api","versao_nova":"2.0","versao_anterior":"1.9","baseline_erro_pct":1.0,
            "limites":{{"erro_pct_max":2.0,"p95_ms_max":800,"saturacao_pct_max":85,
                        "janelas_para_disparar":3,"min_requisicoes":500}},
            "janelas":{janelas}}}"#
    )
}

#[test]
fn demo_dispara_rollback_no_minuto_20() {
    let r = relatorio_demo();
    assert_eq!(r.decisao, "rollback");
    assert_eq!(r.minuto_disparo, Some(20.0));
    assert_eq!(r.janelas.len(), 6);
    // Sequência 10+15+20: 1300+1280+1240 requisições.
    assert_eq!(r.requisicoes_afetadas, 3820);
    // Excedentes sobre baseline 0,9%: (31-11,7)+(58-11,52)+(96-11,16).
    assert!((r.erros_excedentes - 150.62).abs() < 0.01, "{}", r.erros_excedentes);
    assert!(r.projecao_sem_rollback > r.projecao_com_rollback);
    assert_eq!(r.plano.len(), 7);
    assert!((r.duracao_plano_min - 18.0).abs() < 0.001);
}

#[test]
fn demo_e_deterministica_e_bate_com_o_arquivo() {
    let a = relatorio_texto(&relatorio_demo());
    let b = relatorio_texto(&avaliar_json(DEPLOY_DEMO));
    assert_eq!(a, b);
    assert!(a.contains("decisão ROLLBACK"));
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("corda puxada"));
}

#[test]
fn deploy_saudavel_mantem() {
    let r = avaliar_json(&deploy(
        r#"[{"min":0,"requisicoes":1000,"erros":8,"p95_ms":300,"saturacao_pct":50},
            {"min":5,"requisicoes":1100,"erros":9,"p95_ms":320,"saturacao_pct":52}]"#,
    ));
    assert_eq!(r.decisao, "manter");
    assert_eq!(r.minuto_disparo, None);
    assert_eq!(r.requisicoes_afetadas, 0);
}

#[test]
fn violacao_curta_apenas_observa() {
    let r = avaliar_json(&deploy(
        r#"[{"min":0,"requisicoes":1000,"erros":8,"p95_ms":300,"saturacao_pct":50},
            {"min":5,"requisicoes":1000,"erros":40,"p95_ms":300,"saturacao_pct":50}]"#,
    ));
    assert_eq!(r.decisao, "observar");
    assert_eq!(r.minuto_disparo, None);
}

#[test]
fn janela_boa_zera_a_sequencia() {
    let r = avaliar_json(&deploy(
        r#"[{"min":0,"requisicoes":1000,"erros":40,"p95_ms":300,"saturacao_pct":50},
            {"min":5,"requisicoes":1000,"erros":40,"p95_ms":300,"saturacao_pct":50},
            {"min":10,"requisicoes":1000,"erros":5,"p95_ms":300,"saturacao_pct":50},
            {"min":15,"requisicoes":1000,"erros":40,"p95_ms":300,"saturacao_pct":50},
            {"min":20,"requisicoes":1000,"erros":40,"p95_ms":300,"saturacao_pct":50}]"#,
    ));
    assert_eq!(r.decisao, "observar");
    assert_eq!(r.janelas[4].consecutivas, 2);
}

#[test]
fn trafego_insuficiente_nao_conta_nem_zera() {
    let r = avaliar_json(&deploy(
        r#"[{"min":0,"requisicoes":1000,"erros":40,"p95_ms":300,"saturacao_pct":50},
            {"min":5,"requisicoes":100,"erros":50,"p95_ms":300,"saturacao_pct":50},
            {"min":10,"requisicoes":1000,"erros":40,"p95_ms":300,"saturacao_pct":50},
            {"min":15,"requisicoes":1000,"erros":40,"p95_ms":300,"saturacao_pct":50}]"#,
    ));
    assert_eq!(r.decisao, "rollback");
    assert_eq!(r.minuto_disparo, Some(15.0));
    assert!(!r.janelas[1].suficiente);
}

#[test]
fn erro_catastrofico_dispara_na_hora() {
    let r = avaliar_json(&deploy(
        r#"[{"min":0,"requisicoes":1000,"erros":8,"p95_ms":300,"saturacao_pct":50},
            {"min":5,"requisicoes":1000,"erros":150,"p95_ms":300,"saturacao_pct":50}]"#,
    ));
    assert_eq!(r.decisao, "rollback");
    assert_eq!(r.minuto_disparo, Some(5.0));
    assert!(r.motivo.contains("catastrófico"));
}

#[test]
fn p95_e_saturacao_tambem_disparam() {
    let r = avaliar_json(&deploy(
        r#"[{"min":0,"requisicoes":1000,"erros":5,"p95_ms":900,"saturacao_pct":50},
            {"min":5,"requisicoes":1000,"erros":5,"p95_ms":950,"saturacao_pct":90},
            {"min":10,"requisicoes":1000,"erros":5,"p95_ms":990,"saturacao_pct":92}]"#,
    ));
    assert_eq!(r.decisao, "rollback");
    assert!(r.janelas[2].violacoes.iter().any(|v| v.contains("p95")));
    assert!(r.janelas[2].violacoes.iter().any(|v| v.contains("saturação")));
}

#[test]
fn migracao_irreversivel_muda_o_plano() {
    let texto = deploy(
        r#"[{"min":0,"requisicoes":1000,"erros":8,"p95_ms":300,"saturacao_pct":50}]"#,
    )
    .replace("\"baseline_erro_pct\":1.0", "\"baseline_erro_pct\":1.0,\"migracao_irreversivel\":true");
    let r = avaliar_json(&texto);
    assert!(r.plano.iter().any(|p| p.titulo.contains("irreversível")));
    assert!(!r.plano.iter().any(|p| p.titulo.contains("Reverter migração")));
    // Plano com migração irreversível demora mais (6 min no passo de dados).
    assert!((r.duracao_plano_min - 21.0).abs() < 0.001);
}

#[test]
fn entrada_sem_janelas_e_erro() {
    let v = analisar_json(r#"{"servico":"api"}"#).unwrap();
    assert!(ler_entrada(&v).is_err());
    let v = analisar_json(r#"{"janelas":[]}"#).unwrap();
    assert!(ler_entrada(&v).is_err());
}

#[test]
fn parser_json_completo() {
    let v = analisar_json(r#"{"a":[1,-2.5e2,true,false,null,"téxto \"x\" A"],"b":{"c":"d"}}"#)
        .unwrap();
    let lista = v.campo("a").unwrap().lista().unwrap();
    assert_eq!(lista[0], Valor::Num(1.0));
    assert_eq!(lista[1], Valor::Num(-250.0));
    assert_eq!(lista[2], Valor::Bool(true));
    assert_eq!(lista[4], Valor::Nulo);
    assert_eq!(lista[5].texto(), Some("téxto \"x\" A"));
    assert_eq!(v.campo("b").unwrap().campo("c").unwrap().texto(), Some("d"));
    assert!(analisar_json("{quebrado").is_err());
    assert!(analisar_json("{} lixo").is_err());
}

#[test]
fn relatorio_json_tem_os_campos() {
    let j = relatorio_json(&relatorio_demo());
    for campo in ["\"decisao\":\"rollback\"", "\"minuto_disparo\":20.00", "\"plano\":[", "\"janelas\":["] {
        assert!(j.contains(campo), "faltou {campo} em {j}");
    }
    // E volta a ser JSON parseável.
    assert!(analisar_json(&j).is_ok());
}

#[test]
fn rotas_web() {
    let (status, tipo, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(tipo.contains("json"));
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"agente\":\"ara767\""));
    assert!(corpo.contains("\"porta\":7670"));

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"decisao\":\"rollback\""));

    let (status, _, corpo) = rotear("POST", "/api/avaliar", DEPLOY_DEMO);
    assert_eq!(status, 200);
    assert!(corpo.contains("\"minuto_disparo\":20.00"));

    let (status, _, _) = rotear("POST", "/api/avaliar", "{quebrado");
    assert_eq!(status, 400);
    let (status, _, _) = rotear("GET", "/api/avaliar", "");
    assert_eq!(status, 405);
    let (status, _, _) = rotear("GET", "/nada", "");
    assert_eq!(status, 404);
}

#[test]
fn pagina_e_o_paraquedas_reserva() {
    let p = pagina();
    assert!(p.contains("ARA 767"));
    assert!(p.contains("PUXAR A"));
    assert!(p.contains("CORDA"));
    assert!(p.contains("VELAME PRINCIPAL RASGADO"));
    assert!(p.contains("checkout")); // demo embutida no textarea
    assert!(!p.contains("__DEPLOY_DEMO__"));
    assert!(!p.contains("http://cdn") && !p.contains("https://cdn"));
}
