//! Deploy de demonstração embutido: o mesmo arquivo de exemplo/deploy.json,
//! avaliado de forma determinística e offline (dados fictícios fixos).

use crate::json::analisar_json;
use crate::nucleo::{avaliar, ler_entrada, Relatorio};

pub const DEPLOY_DEMO: &str = include_str!("../exemplo/deploy.json");

pub fn relatorio_demo() -> Relatorio {
    let valor = analisar_json(DEPLOY_DEMO).expect("deploy de demonstração é JSON válido");
    let entrada = ler_entrada(&valor).expect("deploy de demonstração segue o esquema");
    avaliar(&entrada)
}
