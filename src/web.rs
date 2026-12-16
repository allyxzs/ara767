//! Servidor web local (só 127.0.0.1) e a página-objeto: o paraquedista em
//! queda com o velame principal rasgado, a corda do paraquedas reserva e o
//! botão de emergência sob a cúpula de vidro. Sem CDN, sem fonte externa —
//! HTML/CSS/JS inline, 100% offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{relatorio_demo, DEPLOY_DEMO};
use crate::json::{analisar_json, relatorio_json};
use crate::nucleo::{avaliar, ler_entrada};

pub const PORTA_PADRAO: u16 = 7670;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 767 · Rollback Automático — corda reserva em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 1_048_576 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let texto = String::from_utf8_lossy(&dados);
    let primeira = texto.lines().next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("GET");
    let caminho = partes.next().unwrap_or("/");
    let corpo = match texto.find("\r\n\r\n") {
        Some(pos) => &texto[pos + 4..],
        None => "",
    };
    let (status, tipo, resposta) = rotear(metodo, caminho, corpo);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    };
    let cabecalho = format!(
        "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        resposta.len()
    );
    s.write_all(cabecalho.as_bytes())?;
    s.write_all(resposta.as_bytes())?;
    s.flush()
}

/// Roteador puro (testável sem socket).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => (200, HTML, pagina()),
        ("GET", "/api/health") => (
            200,
            JSON,
            format!(
                "{{\"ok\":true,\"agente\":\"ara767\",\"nome\":\"Rollback Automático\",\"porta\":{PORTA_PADRAO}}}"
            ),
        ),
        ("GET", "/api/demo") => (200, JSON, relatorio_json(&relatorio_demo())),
        ("POST", "/api/avaliar") => match analisar_json(corpo).and_then(|v| ler_entrada(&v)) {
            Ok(entrada) => (200, JSON, relatorio_json(&avaliar(&entrada))),
            Err(e) => (
                400,
                JSON,
                format!("{{\"erro\":{}}}", crate::json::texto_json(&e)),
            ),
        },
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/avaliar") => (
            405,
            JSON,
            "{\"erro\":\"método não permitido nesta rota\"}".to_string(),
        ),
        _ => (404, JSON, "{\"erro\":\"rota não encontrada\"}".to_string()),
    }
}

pub fn pagina() -> String {
    PAGINA.replace("__DEPLOY_DEMO__", &escapar_textarea(DEPLOY_DEMO))
}

fn escapar_textarea(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 767 · Rollback Automático — puxe a corda reserva</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; font-family: Georgia,'Times New Roman',serif; color:#17324a;
         background:#dcebf3; }
  /* ---------- o céu e a queda ---------- */
  .ceu { position:relative; height:520px; overflow:hidden;
         background:linear-gradient(#7fb2d4 0%, #a9cde4 45%, #dcebf3 78%, #eef5e9 100%); }
  .sol { position:absolute; top:34px; right:70px; width:74px; height:74px; border-radius:50%;
         background:#f7d154; box-shadow:0 0 44px 14px rgba(247,209,84,.55); }
  .nuvem { position:absolute; background:#ffffff; border-radius:60px; opacity:.92; }
  .nuvem::before,.nuvem::after { content:""; position:absolute; background:#fff; border-radius:50%; }
  .n1 { left:4%; top:70px; width:190px; height:44px; }
  .n1::before { left:26px; top:-26px; width:74px; height:74px; }
  .n1::after { right:22px; top:-18px; width:56px; height:56px; }
  .n2 { right:16%; top:150px; width:150px; height:36px; opacity:.8; }
  .n2::before { left:20px; top:-20px; width:58px; height:58px; }
  .n2::after { right:16px; top:-14px; width:44px; height:44px; }
  .n3 { left:30%; top:300px; width:220px; height:40px; opacity:.65; }
  .n3::before { left:34px; top:-22px; width:64px; height:64px; }
  .n3::after { right:28px; top:-16px; width:48px; height:48px; }
  .aviao { position:absolute; left:6%; top:36px; font-size:15px; letter-spacing:.28em;
           color:#33566e; transform:rotate(-4deg); }
  .aviao b { display:block; font-size:30px; letter-spacing:0; }
  .chao { position:absolute; left:0; right:0; bottom:0; height:64px;
          background:linear-gradient(#8fae6b,#6d8a4e); border-top:3px solid #57703d; }
  .chao span { position:absolute; bottom:10px; left:22px; color:#f2f7e9; font-size:13px;
               letter-spacing:.18em; }
  .chao .alvo { position:absolute; right:12%; bottom:6px; width:120px; height:26px;
                border-radius:50%; background:radial-gradient(ellipse,#e8e2cf 0 30%,#b3261e 31% 55%,#e8e2cf 56% 80%,#b3261e 81%); }
  /* velame principal rasgado */
  .velame-rasgado { position:absolute; left:50%; top:64px; width:340px; height:86px;
                    transform:translateX(-50%); }
  .velame-rasgado i { position:absolute; top:0; width:158px; height:78px; display:block;
    background:repeating-linear-gradient(90deg,#33566e 0 26px,#46637c 26px 52px);
    border:3px solid #17324a; }
  .velame-rasgado i:first-child { left:0; border-radius:90px 6px 40px 30px; transform:rotate(-13deg); }
  .velame-rasgado i:last-child { right:0; border-radius:6px 90px 30px 40px; transform:rotate(16deg); }
  .rasgo { position:absolute; left:50%; top:52px; transform:translateX(-50%) rotate(4deg);
           color:#b3261e; font-weight:bold; letter-spacing:.2em; font-size:13px; }
  /* velame reserva: abre quando a corda é puxada */
  .reserva { position:absolute; left:50%; top:44px; width:400px; height:104px;
             transform:translateX(-50%) scale(.12); transform-origin:50% 130%;
             opacity:0; transition:transform .9s cubic-bezier(.2,1.4,.4,1),opacity .3s; }
  .reserva.aberto { transform:translateX(-50%) scale(1); opacity:1; }
  .reserva .copa { height:96px; border:3px solid #7a2d08; border-radius:200px 200px 26px 26px;
    background:repeating-linear-gradient(90deg,#e07b1f 0 40px,#f5f0e2 40px 80px); }
  .linhas { position:absolute; left:50%; top:148px; width:2px; height:118px;
            background:transparent; }
  .linhas i { position:absolute; top:0; width:2px; height:128px; background:#33566e;
              transform-origin:top center; display:block; }
  .linhas i:nth-child(1){ transform:rotate(52deg);} .linhas i:nth-child(2){ transform:rotate(26deg);}
  .linhas i:nth-child(3){ transform:rotate(0deg);}  .linhas i:nth-child(4){ transform:rotate(-26deg);}
  .linhas i:nth-child(5){ transform:rotate(-52deg);}
  /* o paraquedista (o deploy) */
  .saltador { position:absolute; left:50%; top:262px; transform:translateX(-50%);
              text-align:center; transition:top .9s ease; }
  .ceu.salvo .saltador { top:238px; }
  .saltador .cabeca { width:34px; height:34px; margin:0 auto; border-radius:50%;
                      background:#e8b98d; border:3px solid #17324a; }
  .saltador .capacete { width:44px; height:22px; margin:0 auto -16px; position:relative; z-index:2;
                        background:#b3261e; border:3px solid #7c1710; border-radius:24px 24px 4px 4px; }
  .saltador .corpo { width:56px; height:66px; margin:2px auto 0; background:#33566e;
                     border:3px solid #17324a; border-radius:14px 14px 8px 8px; position:relative; }
  .saltador .mochila { position:absolute; inset:8px 10px auto; height:30px; background:#e07b1f;
                       border:2px solid #7a2d08; border-radius:6px; color:#fff; font-size:11px;
                       line-height:28px; letter-spacing:.1em; }
  .saltador .pernas { display:flex; gap:10px; justify-content:center; margin-top:2px; }
  .saltador .pernas i { width:16px; height:44px; background:#46637c; border:3px solid #17324a;
                        border-radius:6px; display:block; }
  .saltador .pernas i:first-child { transform:rotate(14deg); }
  .saltador .pernas i:last-child { transform:rotate(-18deg); }
  .etiqueta { margin-top:8px; display:inline-block; background:#fdfaf2; border:2px dashed #b3261e;
              padding:3px 12px; font-size:14px; }
  /* altímetro */
  .altimetro { position:absolute; right:26px; top:210px; width:118px; height:118px; border-radius:50%;
               background:#fdfaf2; border:6px solid #17324a; box-shadow:0 6px 14px rgba(23,50,74,.35); }
  .altimetro .agulha { position:absolute; left:50%; top:50%; width:4px; height:46px;
                       background:#b3261e; transform-origin:50% 0; transform:translateX(-50%) rotate(128deg);
                       transition:transform .9s ease; }
  .ceu.salvo .altimetro .agulha { transform:translateX(-50%) rotate(38deg); }
  .altimetro b { position:absolute; left:0; right:0; bottom:18px; text-align:center; font-size:11px;
                 letter-spacing:.16em; }
  .altimetro small { position:absolute; left:0; right:0; top:14px; text-align:center; font-size:10px;
                     color:#46637c; letter-spacing:.14em; }
  /* ---------- painel: botão de emergência + diário de bordo ---------- */
  .painel { max-width:980px; margin:-34px auto 44px; position:relative; z-index:3;
            display:grid; grid-template-columns:300px 1fr; gap:22px; padding:0 18px; }
  @media (max-width:760px){ .painel{ grid-template-columns:1fr; } }
  .caixa-botao { background:linear-gradient(#4a4a4a,#333); border:4px solid #1c1c1c; border-radius:14px;
                 padding:20px 16px 16px; text-align:center; color:#f5f0e2;
                 box-shadow:0 10px 22px rgba(0,0,0,.35); }
  .caixa-botao h1 { font-size:19px; margin:0 0 4px; letter-spacing:.06em; }
  .caixa-botao p { font-size:13px; margin:0 0 14px; color:#d8d2c2; }
  .cupula { width:150px; height:150px; margin:0 auto; border-radius:50%;
            background:radial-gradient(circle at 34% 28%, rgba(255,255,255,.75), rgba(255,255,255,.08) 55%);
            border:3px solid rgba(255,255,255,.65); display:flex; align-items:center; justify-content:center; }
  #puxar { width:116px; height:116px; border-radius:50%; border:5px solid #7c1710; cursor:pointer;
           background:radial-gradient(circle at 36% 30%, #e8604c, #b3261e 62%, #8c1d16);
           color:#fff; font-family:Georgia,serif; font-weight:bold; font-size:15px; line-height:1.25;
           box-shadow:0 8px 0 #5f120c, 0 14px 22px rgba(0,0,0,.45); }
  #puxar:active { transform:translateY(6px); box-shadow:0 2px 0 #5f120c; }
  #puxar:disabled { opacity:.65; cursor:wait; }
  .caixa-botao .aviso { margin-top:14px; font-size:12px; letter-spacing:.14em; color:#f7d154; }
  .diario { background:#fdfaf2; border:2px solid #c9bfa5; border-radius:6px; padding:20px 22px;
            box-shadow:0 8px 20px rgba(23,50,74,.22);
            background-image:repeating-linear-gradient(#fdfaf2 0 27px,#eee4cb 27px 28px); }
  .diario h2 { margin:0 0 6px; font-size:20px; }
  .diario p { margin:0 0 12px; font-size:14px; line-height:1.5; }
  textarea { width:100%; height:132px; font-family:ui-monospace,Menlo,monospace; font-size:12px;
             border:2px solid #c9bfa5; border-radius:4px; padding:10px; background:rgba(255,255,255,.8);
             color:#17324a; }
  #veredito { margin-top:14px; font-size:16px; }
  #veredito .selo { display:inline-block; padding:4px 14px; border:3px solid; border-radius:4px;
                    font-weight:bold; letter-spacing:.14em; transform:rotate(-2deg); }
  .selo.rollback { color:#b3261e; border-color:#b3261e; }
  .selo.observar { color:#b35a08; border-color:#b35a08; }
  .selo.manter { color:#2e7d32; border-color:#2e7d32; }
  table { width:100%; border-collapse:collapse; font-size:13px; margin-top:10px; }
  th,td { border-bottom:1px solid #ddd2b8; padding:5px 6px; text-align:right; }
  th:first-child,td:first-child { text-align:left; }
  td.violou { color:#b3261e; font-weight:bold; }
  ol.plano { font-size:14px; line-height:1.55; padding-left:22px; }
  footer { text-align:center; font-size:13px; color:#46637c; padding:0 18px 34px; }
  code { background:#eef3f6; padding:1px 5px; border-radius:3px; }
</style>
</head>
<body>
<section class="ceu" id="ceu">
  <div class="sol"></div>
  <div class="nuvem n1"></div><div class="nuvem n2"></div><div class="nuvem n3"></div>
  <div class="aviao"><b>✈</b>DEPLOY<br>2.4.0</div>
  <div class="velame-rasgado" id="rasgado"><i></i><i></i></div>
  <div class="rasgo">VELAME PRINCIPAL RASGADO</div>
  <div class="reserva" id="reserva"><div class="copa"></div></div>
  <div class="linhas" id="linhas" hidden><i></i><i></i><i></i><i></i><i></i></div>
  <div class="saltador">
    <div class="capacete"></div><div class="cabeca"></div>
    <div class="corpo"><div class="mochila">RESERVA</div></div>
    <div class="pernas"><i></i><i></i></div>
    <div class="etiqueta">checkout · versão nova em queda</div>
  </div>
  <div class="altimetro"><small>ALTITUDE</small><div class="agulha"></div><b>ERRO %</b></div>
  <div class="chao"><span>PRODUÇÃO — NÃO BATA AQUI</span><div class="alvo"></div></div>
</section>

<main class="painel">
  <div class="caixa-botao">
    <h1>ARA 767 · Rollback Automático</h1>
    <p>Deploy ruim desfeito sozinho: métricas pós-deploy vigiadas janela a janela, gatilho sem hesitação.</p>
    <div class="cupula"><button id="puxar" type="button">PUXAR A<br>CORDA<br>RESERVA</button></div>
    <div class="aviso">⚠ EM CASO DE ERRO, PUXE SEM MEDO</div>
  </div>
  <div class="diario">
    <h2>Diário de bordo do salto</h2>
    <p>Cole o JSON do deploy (serviço, versões, limites e as janelas de métricas pós-deploy)
       e puxe a corda: o ARA 767 decide <b>rollback</b>, <b>observar</b> ou <b>manter</b>,
       estima o impacto e monta o plano de retorno. Tudo local, em <code>127.0.0.1:7670</code>.</p>
    <textarea id="deploy" spellcheck="false">__DEPLOY_DEMO__</textarea>
    <div id="veredito">Aguardando o salto… a demo já vem carregada: aperte o botão vermelho.</div>
    <div id="detalhe"></div>
  </div>
</main>
<footer>ARA 767 · família 7xx Engenharia &amp; Qualidade · API local:
<code>GET /api/health</code> · <code>GET /api/demo</code> · <code>POST /api/avaliar</code> ·
nenhum dado sai da sua máquina.</footer>
<script>
const fmt = (v,c=2) => Number(v).toFixed(c).replace('.',',');
document.getElementById('puxar').addEventListener('click', async (ev) => {
  const botao = ev.currentTarget; botao.disabled = true;
  const veredito = document.getElementById('veredito');
  const detalhe = document.getElementById('detalhe');
  try {
    const resp = await fetch('/api/avaliar', {method:'POST',
      headers:{'Content-Type':'application/json'},
      body: document.getElementById('deploy').value});
    const r = await resp.json();
    if (!resp.ok) throw new Error(r.erro || 'JSON inválido');
    const salvo = r.decisao === 'rollback';
    document.getElementById('reserva').classList.toggle('aberto', salvo);
    document.getElementById('linhas').hidden = !salvo;
    document.getElementById('rasgado').style.opacity = salvo ? .25 : 1;
    document.getElementById('ceu').classList.toggle('salvo', salvo);
    veredito.innerHTML = '<span class="selo '+r.decisao+'">'+r.decisao.toUpperCase()+'</span> ' +
      '<b>'+r.servico+' '+r.versao_nova+'</b> → voltar para <b>'+r.versao_anterior+'</b><br>' + r.motivo +
      (r.minuto_disparo !== null ? '<br>Gatilho no minuto <b>'+fmt(r.minuto_disparo,1)+'</b> · ' +
        r.requisicoes_afetadas+' requisições na sequência · '+fmt(r.erros_excedentes,1)+' erros acima do baseline.' : '') +
      '<br>Próximos 30 min: <b>'+fmt(r.projecao_erros_30min_sem_rollback,1)+' erros</b> sem rollback · ' +
      '<b>'+fmt(r.projecao_erros_30min_com_rollback,1)+'</b> com o plano de '+fmt(r.duracao_plano_min,1)+' min.';
    let html = '<table><tr><th>min</th><th>requisições</th><th>erro %</th><th>p95 ms</th><th>saturação %</th><th>violações</th></tr>';
    for (const j of r.janelas) {
      html += '<tr><td>'+fmt(j.min,1)+'</td><td>'+j.requisicoes+'</td><td>'+fmt(j.erro_pct)+'</td><td>'+
        fmt(j.p95_ms,1)+'</td><td>'+fmt(j.saturacao_pct,1)+'</td><td class="'+(j.violacoes.length?'violou':'')+'">'+
        (j.suficiente ? (j.violacoes.join('; ') || '—') : 'tráfego insuficiente')+'</td></tr>';
    }
    html += '</table><h3>Plano de retorno</h3><ol class="plano">';
    for (const p of r.plano) html += '<li><b>'+p.titulo+'</b> ('+fmt(p.minutos,1)+' min) — '+p.detalhe+'</li>';
    detalhe.innerHTML = html + '</ol>';
  } catch (e) {
    veredito.textContent = 'A corda emperrou: ' + e.message;
    detalhe.innerHTML = '';
  } finally { botao.disabled = false; }
});
</script>
</body>
</html>
"##;
