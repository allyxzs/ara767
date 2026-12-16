//! ARA 767 · Rollback Automático — deploy ruim desfeito sozinho, 100% local.
//!
//! Monitora as métricas pós-deploy (taxa de erro, p95, saturação) janela a
//! janela, dispara o rollback quando os limites estouram de forma sustentada
//! (ou de forma catastrófica de uma vez) e monta o plano de retorno passo a
//! passo. Parser JSON próprio, só stdlib, nenhuma crate externa; o servidor
//! escuta apenas em 127.0.0.1:7670.

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
