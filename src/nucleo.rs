//! Núcleo do rollback automático: gatilhos sobre as janelas pós-deploy,
//! decisão (rollback / observar / manter), impacto estimado, projeção dos
//! próximos 30 minutos com e sem rollback e o plano de retorno passo a passo.

use crate::json::Valor;

#[derive(Debug, Clone)]
pub struct Limites {
    pub erro_pct_max: f64,
    pub p95_ms_max: f64,
    pub saturacao_pct_max: f64,
    pub janelas_para_disparar: usize,
    pub min_requisicoes: u64,
}

impl Default for Limites {
    fn default() -> Self {
        Limites {
            erro_pct_max: 2.0,
            p95_ms_max: 800.0,
            saturacao_pct_max: 85.0,
            janelas_para_disparar: 3,
            min_requisicoes: 500,
        }
    }
}

#[derive(Debug, Clone)]
pub struct JanelaBruta {
    pub min: f64,
    pub requisicoes: u64,
    pub erros: u64,
    pub p95_ms: f64,
    pub saturacao_pct: f64,
}

#[derive(Debug, Clone)]
pub struct Entrada {
    pub servico: String,
    pub versao_nova: String,
    pub versao_anterior: String,
    pub baseline_erro_pct: f64,
    pub migracao_irreversivel: bool,
    pub limites: Limites,
    pub janelas: Vec<JanelaBruta>,
}

#[derive(Debug, Clone)]
pub struct JanelaAvaliada {
    pub min: f64,
    pub requisicoes: u64,
    pub erros: u64,
    pub erro_pct: f64,
    pub p95_ms: f64,
    pub saturacao_pct: f64,
    pub suficiente: bool,
    pub violacoes: Vec<String>,
    pub consecutivas: usize,
}

#[derive(Debug, Clone)]
pub struct Passo {
    pub ordem: usize,
    pub titulo: String,
    pub detalhe: String,
    pub minutos: f64,
}

#[derive(Debug, Clone)]
pub struct Relatorio {
    pub servico: String,
    pub versao_nova: String,
    pub versao_anterior: String,
    pub decisao: &'static str, // "rollback" | "observar" | "manter"
    pub motivo: String,
    pub minuto_disparo: Option<f64>,
    pub requisicoes_afetadas: u64,
    pub erros_excedentes: f64,
    pub duracao_plano_min: f64,
    pub projecao_sem_rollback: f64,
    pub projecao_com_rollback: f64,
    pub janelas: Vec<JanelaAvaliada>,
    pub plano: Vec<Passo>,
}

fn texto_de(v: &Valor, campo: &str, padrao: &str) -> String {
    v.campo(campo).and_then(|x| x.texto()).unwrap_or(padrao).to_string()
}
fn num_de(v: &Valor, campo: &str, padrao: f64) -> f64 {
    v.campo(campo).and_then(|x| x.numero()).unwrap_or(padrao)
}

/// Lê a entrada do JSON do deploy. Campos ausentes ganham padrões sensatos;
/// só `janelas` é obrigatório (sem métrica não há o que monitorar).
pub fn ler_entrada(v: &Valor) -> Result<Entrada, String> {
    let janelas_json = v
        .campo("janelas")
        .and_then(|j| j.lista())
        .ok_or("faltou \"janelas\": lista de métricas pós-deploy")?;
    if janelas_json.is_empty() {
        return Err("\"janelas\" está vazia: nada para monitorar".into());
    }
    let mut janelas: Vec<JanelaBruta> = janelas_json
        .iter()
        .map(|j| JanelaBruta {
            min: num_de(j, "min", 0.0),
            requisicoes: num_de(j, "requisicoes", 0.0).max(0.0) as u64,
            erros: num_de(j, "erros", 0.0).max(0.0) as u64,
            p95_ms: num_de(j, "p95_ms", 0.0),
            saturacao_pct: num_de(j, "saturacao_pct", 0.0),
        })
        .collect();
    janelas.sort_by(|a, b| a.min.partial_cmp(&b.min).unwrap_or(std::cmp::Ordering::Equal));

    let padrao = Limites::default();
    let lim = v.campo("limites").cloned().unwrap_or(Valor::Nulo);
    let limites = Limites {
        erro_pct_max: num_de(&lim, "erro_pct_max", padrao.erro_pct_max),
        p95_ms_max: num_de(&lim, "p95_ms_max", padrao.p95_ms_max),
        saturacao_pct_max: num_de(&lim, "saturacao_pct_max", padrao.saturacao_pct_max),
        janelas_para_disparar: (num_de(&lim, "janelas_para_disparar", padrao.janelas_para_disparar as f64)
            .max(1.0)) as usize,
        min_requisicoes: num_de(&lim, "min_requisicoes", padrao.min_requisicoes as f64).max(0.0) as u64,
    };
    Ok(Entrada {
        servico: texto_de(v, "servico", "serviço"),
        versao_nova: texto_de(v, "versao_nova", "nova"),
        versao_anterior: texto_de(v, "versao_anterior", "anterior"),
        baseline_erro_pct: num_de(v, "baseline_erro_pct", 1.0),
        migracao_irreversivel: v
            .campo("migracao_irreversivel")
            .and_then(|x| x.booleano())
            .unwrap_or(false),
        limites,
        janelas,
    })
}

pub fn fmt1(v: f64) -> String {
    format!("{:.1}", v).replace('.', ",")
}
pub fn fmt2(v: f64) -> String {
    format!("{:.2}", v).replace('.', ",")
}

/// Avalia as janelas e decide. Regras do gatilho:
/// - janela com requisições abaixo do mínimo não conta nem zera a sequência
///   (pouco tráfego não prova nada, para nenhum dos lados);
/// - violação = erro %, p95 ou saturação acima do limite;
/// - disparo sustentado: N janelas violadas consecutivas;
/// - disparo imediato: erro % catastrófico (>= 5x o limite e >= 10%) numa
///   única janela com tráfego suficiente — não se espera a sequência.
pub fn avaliar(e: &Entrada) -> Relatorio {
    let lim = &e.limites;
    let limiar_catastrofe = (5.0 * lim.erro_pct_max).max(10.0);
    let mut avaliadas: Vec<JanelaAvaliada> = Vec::new();
    let mut consecutivas = 0usize;
    let mut inicio_sequencia: Option<f64> = None;
    let mut disparo: Option<(f64, String, f64)> = None; // (minuto, motivo, início da sequência)

    for j in &e.janelas {
        let erro_pct = if j.requisicoes > 0 {
            100.0 * j.erros as f64 / j.requisicoes as f64
        } else {
            0.0
        };
        let suficiente = j.requisicoes >= lim.min_requisicoes;
        let mut violacoes = Vec::new();
        if erro_pct > lim.erro_pct_max {
            violacoes.push(format!("erro {}% > {}%", fmt2(erro_pct), fmt2(lim.erro_pct_max)));
        }
        if j.p95_ms > lim.p95_ms_max {
            violacoes.push(format!("p95 {} ms > {} ms", fmt1(j.p95_ms), fmt1(lim.p95_ms_max)));
        }
        if j.saturacao_pct > lim.saturacao_pct_max {
            violacoes.push(format!(
                "saturação {}% > {}%",
                fmt1(j.saturacao_pct),
                fmt1(lim.saturacao_pct_max)
            ));
        }
        if suficiente {
            if violacoes.is_empty() {
                consecutivas = 0;
                inicio_sequencia = None;
            } else {
                if consecutivas == 0 {
                    inicio_sequencia = Some(j.min);
                }
                consecutivas += 1;
            }
        }
        if disparo.is_none() && suficiente {
            if erro_pct >= limiar_catastrofe {
                disparo = Some((
                    j.min,
                    format!(
                        "erro catastrófico de {}% no minuto {} (limiar imediato {}%)",
                        fmt2(erro_pct),
                        fmt1(j.min),
                        fmt2(limiar_catastrofe)
                    ),
                    inicio_sequencia.unwrap_or(j.min),
                ));
            } else if consecutivas >= lim.janelas_para_disparar {
                disparo = Some((
                    j.min,
                    format!(
                        "{} janelas consecutivas violando limites (desde o minuto {}): {}",
                        consecutivas,
                        fmt1(inicio_sequencia.unwrap_or(j.min)),
                        violacoes.join("; ")
                    ),
                    inicio_sequencia.unwrap_or(j.min),
                ));
            }
        }
        avaliadas.push(JanelaAvaliada {
            min: j.min,
            requisicoes: j.requisicoes,
            erros: j.erros,
            erro_pct,
            p95_ms: j.p95_ms,
            saturacao_pct: j.saturacao_pct,
            suficiente,
            violacoes,
            consecutivas,
        });
    }

    let (decisao, motivo, minuto_disparo, inicio) = match &disparo {
        Some((min, motivo, inicio)) => ("rollback", motivo.clone(), Some(*min), *inicio),
        None => {
            let ultima = avaliadas.iter().rev().find(|j| j.suficiente);
            match ultima {
                Some(j) if !j.violacoes.is_empty() => (
                    "observar",
                    format!(
                        "última janela com tráfego suficiente viola ({}), mas a sequência ({}/{}) ainda não fecha o gatilho",
                        j.violacoes.join("; "),
                        j.consecutivas,
                        lim.janelas_para_disparar
                    ),
                    None,
                    j.min,
                ),
                _ => (
                    "manter",
                    "nenhuma janela com tráfego suficiente violando limites no fim da observação"
                        .to_string(),
                    None,
                    avaliadas.last().map(|j| j.min).unwrap_or(0.0),
                ),
            }
        }
    };

    // Impacto: da primeira janela da sequência que disparou até o disparo
    // (ou até o fim, se ainda não disparou).
    let fim_impacto = minuto_disparo.unwrap_or(f64::INFINITY);
    let mut requisicoes_afetadas = 0u64;
    let mut erros_excedentes = 0.0f64;
    if decisao != "manter" {
        for j in &avaliadas {
            if j.min >= inicio && j.min <= fim_impacto {
                requisicoes_afetadas += j.requisicoes;
                let esperado = j.requisicoes as f64 * e.baseline_erro_pct / 100.0;
                erros_excedentes += (j.erros as f64 - esperado).max(0.0);
            }
        }
    }

    let plano = montar_plano(e);
    let duracao_plano_min: f64 = plano.iter().map(|p| p.minutos).sum();

    // Projeção dos próximos 30 min a partir da última janela suficiente:
    // sem rollback, o ritmo de erros atual continua; com rollback, os erros
    // caem linearmente durante o plano até o baseline.
    let (proj_sem, proj_com) = projetar(e, &avaliadas, duracao_plano_min);

    Relatorio {
        servico: e.servico.clone(),
        versao_nova: e.versao_nova.clone(),
        versao_anterior: e.versao_anterior.clone(),
        decisao,
        motivo,
        minuto_disparo,
        requisicoes_afetadas,
        erros_excedentes,
        duracao_plano_min,
        projecao_sem_rollback: proj_sem,
        projecao_com_rollback: proj_com,
        janelas: avaliadas,
        plano,
    }
}

fn projetar(e: &Entrada, avaliadas: &[JanelaAvaliada], duracao_plano: f64) -> (f64, f64) {
    let Some(ultima) = avaliadas.iter().rev().find(|j| j.suficiente) else {
        return (0.0, 0.0);
    };
    // Duração típica de janela: distância entre as duas últimas (padrão 5 min).
    let duracao_janela = if avaliadas.len() >= 2 {
        let d = avaliadas[avaliadas.len() - 1].min - avaliadas[avaliadas.len() - 2].min;
        if d > 0.0 { d } else { 5.0 }
    } else {
        5.0
    };
    let req_por_min = ultima.requisicoes as f64 / duracao_janela;
    let erros_por_min = ultima.erros as f64 / duracao_janela;
    let baseline_por_min = req_por_min * e.baseline_erro_pct / 100.0;
    let sem = erros_por_min * 30.0;
    let durante = duracao_plano.min(30.0);
    // Queda linear do ritmo atual até o baseline durante o plano.
    let com = (erros_por_min + baseline_por_min) / 2.0 * durante
        + baseline_por_min * (30.0 - durante);
    (sem, com)
}

/// Plano de retorno sempre montado (pronto para puxar a corda), com o passo
/// de dados mudando conforme a migração seja reversível ou não.
pub fn montar_plano(e: &Entrada) -> Vec<Passo> {
    let mut passos: Vec<(String, String, f64)> = vec![
        (
            "Congelar o deploy".into(),
            format!("pausar pipelines e impedir novos rollouts de {} {}", e.servico, e.versao_nova),
            1.0,
        ),
        (
            "Drenar o tráfego da versão nova".into(),
            "tirar as instâncias novas do balanceador e esperar as requisições em voo terminarem".into(),
            2.0,
        ),
        (
            format!("Restaurar a versão {}", e.versao_anterior),
            format!("republicar o artefato anterior de {} (imagem/artefato já assinado)", e.servico),
            4.0,
        ),
    ];
    if e.migracao_irreversivel {
        passos.push((
            "Dados: migração irreversível — não reverter schema".into(),
            "manter o schema novo, desligar a feature flag da versão nova e restaurar só o backup pontual se houver corrupção confirmada".into(),
            6.0,
        ));
    } else {
        passos.push((
            "Reverter migração e configuração".into(),
            "rodar a migração reversa e restaurar as configurações da versão anterior".into(),
            3.0,
        ));
    }
    passos.push((
        "Smoke tests na versão restaurada".into(),
        "saúde, login e o fluxo crítico do serviço respondendo dentro do baseline".into(),
        2.0,
    ));
    passos.push((
        "Reabrir o tráfego aos poucos".into(),
        "10% → 50% → 100% conferindo erro e p95 a cada degrau".into(),
        5.0,
    ));
    passos.push((
        "Registrar o incidente".into(),
        "linha do tempo, gatilho que disparou e ação corretiva antes de tentar o deploy de novo".into(),
        1.0,
    ));
    passos
        .into_iter()
        .enumerate()
        .map(|(i, (titulo, detalhe, minutos))| Passo { ordem: i + 1, titulo, detalhe, minutos })
        .collect()
}

pub fn relatorio_texto(r: &Relatorio) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "Deploy {} {} (anterior {}): decisão {}\n",
        r.servico,
        r.versao_nova,
        r.versao_anterior,
        r.decisao.to_uppercase()
    ));
    s.push_str(&format!("Motivo: {}\n", r.motivo));
    if let Some(min) = r.minuto_disparo {
        s.push_str(&format!("Gatilho disparou no minuto {} pós-deploy\n", fmt1(min)));
    }
    s.push_str("Janelas (min · requisições · erro% · p95 ms · saturação% · violações):\n");
    for j in &r.janelas {
        let viol = if !j.suficiente {
            "tráfego insuficiente (não conta)".to_string()
        } else if j.violacoes.is_empty() {
            "—".to_string()
        } else {
            format!("{} (sequência {})", j.violacoes.join("; "), j.consecutivas)
        };
        s.push_str(&format!(
            "  {:>5} · {:>6} · {}% · {} · {}% · {}\n",
            fmt1(j.min),
            j.requisicoes,
            fmt2(j.erro_pct),
            fmt1(j.p95_ms),
            fmt1(j.saturacao_pct),
            viol
        ));
    }
    if r.decisao != "manter" {
        s.push_str(&format!(
            "Impacto até o disparo: {} requisições na sequência, {} erros acima do baseline\n",
            r.requisicoes_afetadas,
            fmt1(r.erros_excedentes)
        ));
    }
    s.push_str(&format!(
        "Projeção 30 min: {} erros sem rollback · {} erros com rollback (plano de {} min)\n",
        fmt1(r.projecao_sem_rollback),
        fmt1(r.projecao_com_rollback),
        fmt1(r.duracao_plano_min)
    ));
    s.push_str("Plano de rollback (pronto para puxar a corda):\n");
    for p in &r.plano {
        s.push_str(&format!("  {}. {} ({} min) — {}\n", p.ordem, p.titulo, fmt1(p.minutos), p.detalhe));
    }
    s
}
