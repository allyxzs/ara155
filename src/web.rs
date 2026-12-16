//! Servidor local (std TcpListener) + página escura vinho/laranja.
//! Herói: duelo "parece × significa" dos falsos amigos.
use crate::{json, nucleo};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};

pub const PAGINA: &str = r##"<!DOCTYPE html><html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 155 · Espanhol Essencial</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:#ffedd5;min-height:100vh;
background:radial-gradient(900px 520px at 12% -10%,#7c2d1255,transparent),linear-gradient(155deg,#160709,#220a0e 55%,#180409)}
header{max-width:1120px;margin:auto;padding:34px 22px 4px;display:flex;justify-content:space-between;gap:16px;flex-wrap:wrap}
h1{margin:0;font-size:clamp(30px,5vw,52px)}h1 span{color:#fb923c;text-shadow:0 0 24px #fb923c88}
.sub{color:#fdba74;margin:6px 0}.pill{display:inline-block;padding:7px 14px;border:1px solid #fb923c55;border-radius:999px;
background:#ffffff10;backdrop-filter:blur(10px);color:#fed7aa;margin:0 6px 8px 0;cursor:pointer}
.pill.on{background:#ea580c;color:#fff;box-shadow:0 0 18px #fb923c66}
main{max-width:1120px;margin:auto;padding:14px 22px 44px;display:grid;grid-template-columns:1.3fr .7fr;gap:18px}
@media(max-width:840px){main{grid-template-columns:1fr}}
.card{background:linear-gradient(150deg,#ffffff14,#ffffff06);border:1px solid #fdba7433;border-radius:24px;
padding:22px;backdrop-filter:blur(14px);box-shadow:0 18px 44px #0008}
.duelo{display:grid;grid-template-columns:1fr auto 1fr;gap:14px;align-items:stretch;text-align:center}
.lado{border-radius:20px;padding:26px 14px;background:#ffffff08;border:1px solid #fdba7433}
.lado .rot{text-transform:uppercase;letter-spacing:.2em;font-size:11px;color:#fdba74}
.lado .palavra{font-size:clamp(26px,4.4vw,44px);font-weight:800;margin:10px 0;line-height:1.1}
.lado.parece .palavra{color:#fca5a5;text-decoration:line-through;text-decoration-color:#ef444488}
.lado.significa{border-color:#fb923c88;box-shadow:0 0 26px #fb923c33}
.lado.significa .palavra{color:#fb923c}
.vs{align-self:center;width:58px;height:58px;border-radius:50%;background:#ea580c;color:#fff;font-weight:900;
display:flex;align-items:center;justify-content:center;box-shadow:0 0 22px #fb923c88}
.exemplo{text-align:center;color:#fed7aa;margin-top:16px}.exemplo b{color:#fff}
button{background:#ea580c;color:#fff;border:0;border-radius:999px;padding:11px 20px;font:inherit;cursor:pointer;box-shadow:0 0 16px #fb923c55}
.stats{display:grid;grid-template-columns:repeat(3,1fr);gap:12px}.stat{text-align:center;padding:14px 6px}
.stat b{font-size:36px;color:#fb923c;display:block}.stat span{color:#fdba74;font-size:13px}
.linha{border-bottom:1px solid #fdba7422;padding:10px 2px}.linha small{color:#fdba74;display:block}
.op{display:block;width:100%;text-align:left;margin:8px 0;background:#ffffff10;border:1px solid #fdba7433;box-shadow:none}
.nota{color:#fdba74;font-size:13px}.perigo{color:#f87171;letter-spacing:2px}
</style></head><body>
<header><div><h1>Espanhol <span>Essencial</span></h1>
<p class="sub">ARA 155 · primeiras frases e falsos amigos · 127.0.0.1:1550</p>
<div id="temas"></div></div><div class="card stats" style="min-width:320px">
<div class="stat"><b>20</b><span>falsos amigos</span></div>
<div class="stat"><b>12</b><span>frases</span></div>
<div class="stat"><b id="n-placar">–</b><span>no quiz</span></div></div></header>
<main><section><div class="card"><p class="nota" id="h-tema">falso amigo</p>
<div class="duelo"><div class="lado parece"><div class="rot">parece, mas não é</div>
<div class="palavra" id="h-parece">…</div></div><div class="vs">×</div>
<div class="lado significa"><div class="rot" id="h-esp">significa</div>
<div class="palavra" id="h-significa">…</div></div></div>
<p class="exemplo" id="h-exemplo"></p>
<p style="text-align:center"><button id="proximo">Próximo falso amigo →</button></p></div>
<div class="card" style="margin-top:18px"><h2>Primeiras frases</h2><div id="frases"></div></div></section>
<aside><div class="card"><h2>Quiz: falso amigo × significado real</h2>
<p class="nota">A opção “parece” é a armadilha. Placar corrigido localmente pela API.</p>
<div id="quiz"></div><p id="resultado"></p></div>
<div class="card" style="margin-top:18px"><h2>Todos os falsos amigos</h2><div id="lista"></div>
<p class="nota">Tudo offline: nada sai da máquina.</p></div></aside></main>
<script>
let dados=null,tema='todos',i=0,respostas={};
const $=id=>document.getElementById(id),esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
function filtrados(){return dados.falsos_amigos.filter(f=>tema==='todos'||f.tema===tema)}
function heroi(){const l=filtrados(),f=l[i%l.length];
$('h-tema').innerHTML='tema: '+esc(f.tema)+' · perigo <span class="perigo">'+'●'.repeat(f.perigo)+'</span>';
$('h-parece').textContent=f.parece;$('h-esp').textContent=f.espanhol+' significa';
$('h-significa').textContent=f.significa;
$('h-exemplo').innerHTML='<b>'+esc(f.exemplo)+'</b><br>'+esc(f.traducao);
$('lista').innerHTML=l.map(x=>'<div class="linha"><b>'+esc(x.espanhol)+'</b> = '+esc(x.significa)+
'<small>não é “'+esc(x.parece)+'”</small></div>').join('')}
function quiz(){const p=dados.quiz[Object.keys(respostas).length];
if(!p){fetch('/api/quiz',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({respostas})})
.then(r=>r.json()).then(r=>{$('n-placar').textContent=r.acertos+'/'+r.total;
$('resultado').innerHTML='<b>'+r.percentual+'%</b> · '+esc(r.nivel)+'<br><span class="nota">Revisar ids: '+(r.revisar.join(', ')||'nenhum')+'</span>';
$('quiz').innerHTML='<button onclick="respostas={};quiz()">Jogar de novo</button>'});return}
$('quiz').innerHTML='<p>O que significa <b>'+esc(p.espanhol)+'</b>?</p>'+
p.opcoes.map(o=>'<button class="op" data-op="'+esc(o)+'">'+esc(o)+'</button>').join('');
document.querySelectorAll('.op').forEach(b=>b.onclick=()=>{respostas[p.id]=b.dataset.op;quiz()})}
fetch('/api/demo').then(r=>r.json()).then(d=>{dados=d;
const temas=['todos',...new Set(d.falsos_amigos.map(f=>f.tema))];
$('temas').innerHTML=temas.map(c=>'<span class="pill'+(c==='todos'?' on':'')+'" data-c="'+c+'">'+c+'</span>').join('');
document.querySelectorAll('.pill').forEach(p=>p.onclick=()=>{tema=p.dataset.c;i=0;
document.querySelectorAll('.pill').forEach(x=>x.classList.toggle('on',x===p));heroi()});
$('frases').innerHTML=d.frases.map(f=>'<div class="linha"><b>'+esc(f.espanhol)+'</b> · '+esc(f.portugues)+
'<small>/'+esc(f.pronuncia)+'/ · '+esc(f.categoria)+'</small></div>').join('');
heroi();quiz()});
$('proximo').onclick=()=>{i++;heroi()};
</script></body></html>"##;

fn responder(stream: &mut TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = match codigo { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
    let resp = format!("HTTP/1.1 {codigo} {status}\r\nContent-Type: {tipo}\r\n\
Content-Length: {}\r\nConnection: close\r\n\r\n{corpo}", corpo.len());
    let _ = stream.write_all(resp.as_bytes());
}
fn atender(mut stream: TcpStream) {
    let mut leitor = BufReader::new(match stream.try_clone() { Ok(s) => s, Err(_) => return });
    let mut linha = String::new();
    if leitor.read_line(&mut linha).is_err() { return; }
    let mut partes = linha.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let rota = partes.next().unwrap_or("/").to_string();
    let mut tamanho = 0usize;
    loop {
        let mut h = String::new();
        if leitor.read_line(&mut h).is_err() || h.trim().is_empty() { break; }
        if let Some((nome, valor)) = h.split_once(':') {
            if nome.trim().eq_ignore_ascii_case("content-length") {
                tamanho = valor.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut corpo = vec![0u8; tamanho.min(1_000_000)];
    let _ = leitor.read_exact(&mut corpo);
    let corpo = String::from_utf8_lossy(&corpo).to_string();
    match (metodo.as_str(), rota.as_str()) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(&mut stream, 200, "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara155\",\"porta\":{}}}", nucleo::PORTA)),
        ("GET", "/api/demo") => responder(&mut stream, 200, "application/json; charset=utf-8",
            &nucleo::demo_json()),
        ("POST", "/api/quiz") => {
            let resultado = json::extrair_respostas(&corpo)
                .and_then(|r| nucleo::corrigir(&r, 8));
            match resultado {
                Ok(r) => responder(&mut stream, 200, "application/json; charset=utf-8",
                    &nucleo::resultado_json(&r)),
                Err(e) => responder(&mut stream, 400, "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", json::aspas(&e))),
            }
        }
        _ => responder(&mut stream, 404, "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}"),
    }
}
pub fn servir_listener(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(s) = stream { std::thread::spawn(move || atender(s)); }
    }
}
pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 155 Espanhol Essencial em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    servir_listener(listener);
    Ok(())
}
