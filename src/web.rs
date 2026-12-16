//! Servidor web local (só 127.0.0.1) e a página-objeto: o boletim
//! escolar pautado, com notas à caneta azul/vermelha e carimbo torto.
//! Sem CDN, sem fonte externa — HTML/CSS/JS inline, 100% offline.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{boletim_demo, SUITE_DEMO_JSON};
use crate::json::{boletim_json, campo_string};
use crate::nucleo::{avaliar, suite_de_json};

pub const PORTA_PADRAO: u16 = 7510;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 751 · Qualidade de Testes — boletim em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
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
            format!("{{\"ok\":true,\"agente\":\"ara751\",\"porta\":{PORTA_PADRAO}}}"),
        ),
        ("GET", "/api/demo") => (200, JSON, boletim_json(&boletim_demo())),
        ("POST", "/api/analisar") => {
            // aceita a suíte JSON pura ou {"json": "<suíte em texto>"}
            let texto = if corpo.contains("\"testes\"") {
                corpo.to_string()
            } else {
                match campo_string(corpo, "json") {
                    Some(j) => j,
                    None => {
                        return (
                            400,
                            JSON,
                            "{\"erro\":\"envie a suíte JSON pura ou {\\\"json\\\": \\\"...\\\"}\"}"
                                .to_string(),
                        )
                    }
                }
            };
            match suite_de_json(&texto) {
                Ok(suite) => (200, JSON, boletim_json(&avaliar(&suite))),
                Err(e) => (
                    400,
                    JSON,
                    format!("{{\"erro\":{}}}", crate::json::texto_json(&e)),
                ),
            }
        }
        ("GET", _) => (404, JSON, "{\"erro\":\"rota não encontrada\"}".to_string()),
        _ => (405, JSON, "{\"erro\":\"método não permitido\"}".to_string()),
    }
}

pub fn pagina() -> String {
    PAGINA.replace("__SUITE_DEMO__", &escapar_html(SUITE_DEMO_JSON))
}

fn escapar_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 751 · Qualidade de Testes — boletim da suíte</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; padding:28px 16px 48px; color:#2e2a24;
    font-family: Georgia, "Times New Roman", serif;
    background:
      repeating-linear-gradient(0deg, #8a6b4a 0 74px, #7a5d3f 74px 78px),
      #8a6b4a; }
  .folha { max-width:880px; margin:0 auto; background:#fdfaf0;
    border:1px solid #c9bfa5; box-shadow:0 14px 34px rgba(40,26,10,.45);
    padding:34px 44px 40px 78px; position:relative; transform:rotate(-.4deg);
    background-image:
      linear-gradient(90deg, transparent 56px, #e5a3a3 56px, #e5a3a3 58px, transparent 58px),
      repeating-linear-gradient(0deg, transparent 0 29px, #b9cfe3 29px 30px); }
  .furo { position:absolute; left:18px; width:20px; height:20px; border-radius:50%;
    background:#8a6b4a; border:2px solid #c9bfa5; }
  .escola { text-align:center; letter-spacing:3px; font-size:13px; color:#5b4a33;
    text-transform:uppercase; margin:0; }
  h1 { text-align:center; font-size:34px; margin:6px 0 2px; font-weight:normal; }
  .slogan { text-align:center; font-style:italic; color:#5b4a33; margin:0 0 18px; }
  .aluna { font-size:16px; margin:0 0 4px; }
  .aluna b { border-bottom:1px dotted #5b4a33; padding:0 6px; }
  table { width:100%; border-collapse:collapse; margin:14px 0 6px; }
  th { text-align:left; font-size:13px; letter-spacing:2px; text-transform:uppercase;
    color:#5b4a33; border-bottom:2px solid #5b4a33; padding:6px 8px; }
  td { padding:9px 8px; border-bottom:1px solid #d8cdb2; vertical-align:top; }
  .disciplina { font-size:19px; }
  .obs { font-size:13.5px; color:#6b5d45; font-style:italic; }
  .nota { font-size:27px; white-space:nowrap; }
  .azul { color:#1d4e9e; } .laranja { color:#b06a00; } .vermelha { color:#c0272d; }
  .trilho { position:relative; height:14px; background:#efe8d5;
    border:1px solid #c9bfa5; min-width:150px; margin-top:8px; }
  .preenchido { height:100%; }
  .marca7 { position:absolute; left:70%; top:-4px; bottom:-4px; width:2px; background:#2e2a24; }
  .media-final { display:flex; align-items:center; gap:26px; flex-wrap:wrap;
    margin:22px 0 4px; }
  .media-final .rotulo { font-size:19px; }
  .media-final .valor { font-size:52px; line-height:1; }
  .carimbo { border:5px solid; border-radius:9px; padding:8px 22px;
    font-size:30px; font-weight:bold; letter-spacing:3px; transform:rotate(-9deg);
    opacity:.88; text-transform:uppercase; }
  .assinatura { margin:30px 0 0; display:flex; gap:60px; flex-wrap:wrap; }
  .assinatura div { flex:1; min-width:220px; text-align:center; font-size:13px; color:#5b4a33; }
  .assinatura .linha { border-bottom:1.5px solid #5b4a33; height:34px;
    font-family:"Segoe Script", "Brush Script MT", cursive; font-size:24px; color:#1d4e9e; }
  h2 { font-size:22px; font-weight:normal; margin:30px 0 8px;
    border-bottom:1px solid #c9bfa5; padding-bottom:4px; }
  ul.expostos, ol.recomendacoes { margin:8px 0; padding-left:22px; line-height:1.55; }
  .rotulo-tag { display:inline-block; font-size:12px; border:1.5px solid #c0272d;
    color:#c0272d; border-radius:20px; padding:0 8px; margin-left:4px;
    transform:rotate(-1.5deg); }
  textarea { width:100%; min-height:150px; font-family:ui-monospace, Menlo, monospace;
    font-size:12.5px; background:rgba(255,255,255,.65); border:1.5px solid #c9bfa5;
    padding:10px; color:#2e2a24; }
  button { font-family:Georgia, serif; font-size:17px; cursor:pointer;
    background:#1d4e9e; color:#fdfaf0; border:none; border-radius:6px;
    padding:10px 22px; margin-top:10px; box-shadow:0 3px 0 #12325f; }
  button:active { transform:translateY(2px); box-shadow:0 1px 0 #12325f; }
  #aviso { margin-left:14px; font-style:italic; color:#5b4a33; }
  footer { max-width:880px; margin:22px auto 0; text-align:center;
    color:#f3e9d2; font-size:14px; text-shadow:0 1px 2px rgba(0,0,0,.5); }
  @media (max-width:640px) { .folha { padding:26px 18px 32px 66px; }
    .nota { font-size:22px; } .carimbo { font-size:22px; } }
</style>
</head>
<body>
<div class="folha">
  <span class="furo" style="top:70px"></span>
  <span class="furo" style="top:50%"></span>
  <span class="furo" style="bottom:70px"></span>
  <p class="escola">Escola de Engenharia de Software · Família ARA 7xx</p>
  <h1>Boletim da suíte</h1>
  <p class="slogan">ARA 751 · Qualidade de Testes — testes fracos, lentos e redundantes, expostos à caneta vermelha.</p>
  <p class="aluna">Aluna: suíte <b id="suite">…</b> &nbsp;·&nbsp; <span id="resumo">lançando notas…</span></p>

  <table>
    <thead><tr><th>Disciplina</th><th>Nota</th><th style="width:34%">Progresso até o 10</th></tr></thead>
    <tbody id="disciplinas"></tbody>
  </table>

  <div class="media-final">
    <span class="rotulo">Média final</span>
    <span class="valor" id="media">–</span>
    <span class="carimbo" id="carimbo">…</span>
  </div>
  <p class="obs" id="economia"></p>

  <h2>Testes expostos (nota abaixo de 7)</h2>
  <ul class="expostos" id="expostos"></ul>

  <h2>Recomendações da professora</h2>
  <ol class="recomendacoes" id="recomendacoes"></ol>

  <div class="assinatura">
    <div><div class="linha">Prof.ª Qualidade</div>assinatura da professora</div>
    <div><div class="linha"></div>assinatura do responsável pela suíte</div>
  </div>

  <h2>Lançar as notas da sua suíte</h2>
  <p class="obs">Cole o JSON da suíte (mesmo formato de <code>exemplo/suite.json</code>):
    nome, duração em ms, asserts, ramos cobertos/total, flaky e assinatura de cada teste.
    Nada sai desta máquina.</p>
  <label for="json" style="position:absolute;left:-9999px">JSON da suíte</label>
  <textarea id="json" spellcheck="false">__SUITE_DEMO__</textarea>
  <div>
    <button id="analisar" type="button">Lançar notas</button>
    <span id="aviso" role="status"></span>
  </div>
</div>
<footer>ARA 751 roda só na sua máquina (127.0.0.1:7510) — nenhum teste sai daqui.
  Nota não é destino: é conversa para a próxima refatoração.</footer>

<script>
const $ = id => document.getElementById(id);
const esc = s => String(s).replace(/[&<>"]/g, c =>
  ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
const fmt1 = v => v.toFixed(1).replace('.', ',');
const fmtMs = v => Math.round(v).toLocaleString('pt-BR') + ' ms';
const classe = nota => nota >= 7 ? 'azul' : (nota >= 5 ? 'laranja' : 'vermelha');
const corHex = nota => nota >= 7 ? '#1d4e9e' : (nota >= 5 ? '#b06a00' : '#c0272d');

function renderizar(b) {
  $('suite').textContent = '"' + b.suite + '"';
  $('resumo').textContent = b.total_testes + ' testes · ' + fmtMs(b.duracao_total_ms) +
    ' no total (p95 ' + fmtMs(b.duracao_p95_ms) + ') · ' + b.sem_assert +
    ' sem assert · ' + b.lentos + ' lentos · ' + b.redundantes +
    ' redundantes · ' + b.instaveis + ' instáveis · referência ' + b.data_referencia;
  $('disciplinas').innerHTML = b.disciplinas.map(d =>
    '<tr><td><span class="disciplina">' + esc(d.nome) + '</span><br>' +
    '<span class="obs">' + esc(d.observacao) + '</span></td>' +
    '<td class="nota ' + classe(d.nota) + '">' + fmt1(d.nota) + ' (' + d.conceito + ')</td>' +
    '<td><div class="trilho"><div class="preenchido" style="width:' + (d.nota * 10) +
    '%;background:' + corHex(d.nota) + '"></div><div class="marca7"></div></div></td></tr>'
  ).join('');
  $('media').textContent = fmt1(b.nota_final);
  $('media').className = 'valor ' + classe(b.nota_final);
  const carimbo = $('carimbo');
  carimbo.textContent = b.carimbo;
  carimbo.style.color = corHex(b.nota_final);
  carimbo.style.borderColor = corHex(b.nota_final);
  $('economia').textContent = b.economia_potencial_ms > 0
    ? 'Economia potencial: ' + fmtMs(b.economia_potencial_ms) +
      ' por execução removendo cópias e cortando o excesso dos muito lentos.'
    : 'Sem economia óbvia: nada redundante nem muito lento.';
  const expostos = b.testes.filter(t => t.nota < 7)
    .sort((a, c) => a.nota - c.nota);
  $('expostos').innerHTML = expostos.length ? expostos.map(t =>
    '<li><b class="' + classe(t.nota) + '">' + fmt1(t.nota) + ' (' + t.conceito + ')</b> ' +
    esc(t.nome) + ' — ' + fmtMs(t.duracao_ms) + ', ' + t.asserts + ' assert(s)' +
    t.rotulos.map(r => '<span class="rotulo-tag">' + esc(r) + '</span>').join('') + '</li>'
  ).join('') : '<li>Nenhum — turma exemplar.</li>';
  $('recomendacoes').innerHTML = b.recomendacoes.map(r =>
    '<li>' + esc(r) + '</li>').join('');
}
fetch('/api/demo').then(r => r.json()).then(renderizar)
  .catch(() => { $('resumo').textContent = 'Não consegui falar com a API local.'; });
$('analisar').addEventListener('click', () => {
  $('aviso').textContent = 'corrigindo a prova…';
  fetch('/api/analisar', { method:'POST', headers:{'Content-Type':'application/json'},
    body: $('json').value })
    .then(r => r.json()).then(b => {
      if (b.erro) { $('aviso').textContent = 'Ops: ' + b.erro; return; }
      $('aviso').textContent = 'notas lançadas: média ' + fmt1(b.nota_final) +
        ' — ' + b.carimbo + '.';
      renderizar(b);
      window.scrollTo({ top: 0, behavior: 'smooth' });
    }).catch(() => { $('aviso').textContent = 'Falha ao chamar a API local.'; });
});
</script>
</body>
</html>
"##;
