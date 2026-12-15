//! Interface-objeto: mala de viagem de couro coberta de adesivos de
//! destinos, com etiqueta de bagagem pendurada (resumo) e cartões de
//! embarque (lembretes e roteiro). Sem CDN, sem esqueleto genérico.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 691 — Automações de Viagem</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#2b2118;min-height:100vh;
background:#22333a repeating-linear-gradient(45deg,#22333a 0 34px,#263a42 34px 36px,#22333a 36px 68px,#1d2c33 68px 70px)}
header{text-align:center;padding:22px 10px 2px;color:#f3e7d3}
h1{margin:0;font-size:34px;letter-spacing:1px}
.sub{margin:5px 0 0;color:#cbb98f}
main{max-width:1120px;margin:14px auto;padding:0 14px 40px;display:grid;
grid-template-columns:1.35fr .85fr;gap:22px;align-items:start}
@media(max-width:840px){main{grid-template-columns:1fr}}
/* ---- a mala ---- */
.mala-wrap{position:relative;padding-top:44px}
.alca{position:absolute;top:6px;left:50%;transform:translateX(-50%);width:230px;height:58px;
border:13px solid #4a2f18;border-bottom:none;border-radius:120px 120px 0 0;z-index:0}
.alca::after{content:"";position:absolute;left:50%;top:-17px;transform:translateX(-50%);
width:118px;height:24px;background:#6b4423;border:3px solid #4a2f18;border-radius:12px}
.mala{position:relative;z-index:1;border-radius:34px;padding:26px 30px 30px;min-height:560px;
background:linear-gradient(160deg,#9a6a3d,#7c4f24 55%,#6e4520);
border:5px solid #4a2f18;box-shadow:0 22px 34px #0009,inset 0 0 60px #0006}
.mala::before{content:"";position:absolute;inset:14px;border:3px dashed #e8cf9f88;border-radius:24px;pointer-events:none}
.cinta{position:absolute;top:0;bottom:0;width:52px;background:linear-gradient(90deg,#54341a,#6b4423,#54341a);
border-left:3px solid #3c2512;border-right:3px solid #3c2512}
.cinta.e{left:64px}.cinta.d{right:64px}
.fecho{position:absolute;left:50%;transform:translateX(-50%);width:74px;height:46px;
background:linear-gradient(#e3c078,#b08d4f);border:4px solid #6e521f;border-radius:9px;z-index:3}
.fecho::after{content:"";position:absolute;left:50%;top:8px;transform:translateX(-50%);
width:16px;height:16px;border-radius:50%;background:#4a2f18}
.cantoneira{position:absolute;width:64px;height:64px;background:linear-gradient(135deg,#d9b36c,#a87f35);
border:3px solid #6e521f;z-index:2}
.cantoneira.tl{top:-3px;left:-3px;border-radius:32px 6px 26px 6px}
.cantoneira.tr{top:-3px;right:-3px;border-radius:6px 32px 6px 26px}
.cantoneira.bl{bottom:-3px;left:-3px;border-radius:6px 26px 6px 32px}
.cantoneira.br{bottom:-3px;right:-3px;border-radius:26px 6px 32px 6px}
.adesivo{position:absolute;display:flex;flex-direction:column;align-items:center;justify-content:center;
text-align:center;color:#fff8e6;font-weight:bold;letter-spacing:1px;border:3px solid #fff8e6;
box-shadow:2px 3px 6px #0007;z-index:2;padding:4px 8px}
.adesivo small{font-weight:normal;letter-spacing:2px;font-size:9px}
.oval{border-radius:50%}.redondo{border-radius:50%;aspect-ratio:1}
.destino-grande{position:relative;z-index:2;margin:26px auto 4px;width:fit-content;max-width:92%;
background:#b5533c;color:#fff8e6;border:4px solid #fff8e6;border-radius:50%;padding:16px 44px;
transform:rotate(-3deg);text-align:center;box-shadow:3px 5px 9px #0008}
.destino-grande b{font-size:30px;letter-spacing:3px;text-transform:uppercase}
.destino-grande small{display:block;letter-spacing:3px;font-size:11px}
/* lista de papel colada com fita na mala */
.lista{position:relative;z-index:2;background:#fffdf0;margin:22px 66px 0;padding:16px 20px 12px;
transform:rotate(-.6deg);box-shadow:4px 6px 12px #0007;border-radius:3px;
background-image:repeating-linear-gradient(#fffdf0 0 27px,#d9e2ec 27px 28px)}
.lista::before{content:"";position:absolute;top:-13px;left:50%;transform:translateX(-50%) rotate(2deg);
width:130px;height:26px;background:#e8d9a0cc;border-left:2px dashed #b3a37e;border-right:2px dashed #b3a37e}
.lista h2{margin:2px 0 8px;font-size:19px;text-transform:uppercase;letter-spacing:1px}
.tarefa{display:flex;gap:9px;align-items:baseline;padding:4px 0;font-size:15px;line-height:1.35}
.tarefa .caixa{flex:none;width:17px;height:17px;border:2px solid #6a5a44;border-radius:3px;
text-align:center;line-height:15px;font-size:14px;color:#2e7d6b;background:#fff}
.tarefa .prazo{margin-left:auto;flex:none;font-size:12px;color:#6a5a44;text-align:right}
.selo{flex:none;font-size:10px;font-weight:bold;letter-spacing:1px;color:#fff;border-radius:9px;padding:1px 8px}
.s-feita{background:#2e7d6b}.s-vencida{background:#b5533c}.s-hoje{background:#c9932b}
.s-proxima{background:#d97b29}.s-ok{background:#3a6ea5}
.feita-t{opacity:.6;text-decoration:line-through}
/* ---- etiqueta de bagagem ---- */
.coluna{display:flex;flex-direction:column;gap:20px}
.etiqueta{position:relative;background:#f7ecd2;border:3px solid #8a6a3f;border-radius:14px;
padding:20px 22px 16px;transform:rotate(2.2deg);box-shadow:5px 8px 16px #0008;margin-top:34px}
.etiqueta::before{content:"";position:absolute;top:-46px;left:44px;width:5px;height:52px;
background:repeating-linear-gradient(#cbb98f 0 6px,#8a6a3f 6px 8px);transform:rotate(9deg);transform-origin:bottom}
.etiqueta::after{content:"";position:absolute;top:12px;left:30px;width:20px;height:20px;border-radius:50%;
background:#22333a;border:4px solid #b08d4f}
.etiqueta h2{margin:0 0 4px 34px;font-size:21px;letter-spacing:2px;text-transform:uppercase}
.etiqueta .rota{margin-left:34px;color:#6a5a44;font-size:14px}
.barra{height:20px;background:#e3d3ae;border:2px solid #8a6a3f;border-radius:11px;overflow:hidden;margin:14px 0 6px}
.barra i{display:block;height:100%;background:repeating-linear-gradient(45deg,#2e7d6b 0 14px,#35957e 14px 28px)}
.numeros{display:flex;gap:10px;flex-wrap:wrap;margin-top:10px}
.numero{flex:1;min-width:86px;text-align:center;background:#fffdf0;border:2px dashed #b3a37e;border-radius:9px;padding:8px 4px}
.numero b{display:block;font-size:24px}.numero span{font-size:11px;letter-spacing:1px;text-transform:uppercase;color:#6a5a44}
.doc{font-size:14px;padding:5px 0;border-bottom:1px dashed #cbb98f}
.aviso{font-size:13.5px;background:#fbe9dd;border-left:5px solid #b5533c;padding:7px 10px;margin:8px 0;border-radius:0 7px 7px 0}
/* ---- cartões de embarque ---- */
.cartao{position:relative;background:#fffdf6;border-radius:12px;overflow:hidden;box-shadow:5px 8px 16px #0008}
.cartao .topo{background:#2e5f74;color:#fff8e6;padding:10px 18px;display:flex;justify-content:space-between;
letter-spacing:2px;text-transform:uppercase;font-size:14px;font-weight:bold}
.cartao .corpo{padding:12px 18px 16px}
.cartao .picote{border-top:3px dashed #b3a37e;margin:0 12px;position:relative}
.cartao .picote::before,.cartao .picote::after{content:"";position:absolute;top:-11px;width:20px;height:20px;
border-radius:50%;background:#22333a}
.cartao .picote::before{left:-23px}.cartao .picote::after{right:-23px}
.lembrete,.dia{font-size:14.5px;padding:6px 0;border-bottom:1px dotted #cbb98f}
.lembrete b,.dia b{color:#2e5f74}
.fora{color:#b5533c;font-weight:bold}
/* ---- formulário de alfândega ---- */
.alfandega{grid-column:1/-1;background:#f7ecd2;border:3px solid #8a6a3f;border-radius:8px;
padding:18px 22px;box-shadow:5px 8px 16px #0008;position:relative}
.alfandega h2{margin:0 0 4px;text-transform:uppercase;letter-spacing:2px;font-size:19px}
.alfandega .carimbo{position:absolute;right:22px;top:14px;transform:rotate(8deg);color:#b5533c;
border:3px solid #b5533c;border-radius:8px;padding:3px 12px;font-weight:bold;letter-spacing:2px;opacity:.75}
textarea{width:100%;min-height:170px;font-family:'Courier New',monospace;font-size:12.5px;
border:2px solid #8a6a3f;border-radius:6px;background:#fffdf6;padding:10px}
button{background:#b5533c;color:#fff8e6;border:3px solid #7c3524;border-radius:9px;padding:10px 22px;
font:inherit;font-weight:bold;letter-spacing:1px;cursor:pointer;box-shadow:3px 3px 0 #7c3524}
button:hover{background:#c4644c}
.nota{font-size:13px;color:#6a5a44}
footer{text-align:center;color:#cbb98f;font-size:13px;padding:0 14px 30px}
</style></head><body>
<header><h1>🧳 Automações de Viagem</h1>
<p class="sub">ARA 691 · check-in, documentos e roteiro preparados no automático — 127.0.0.1:6910, tudo local</p></header>
<main>
<section class="mala-wrap" aria-label="Mala de viagem com adesivos e checklist">
<div class="alca"></div>
<div class="mala">
<div class="cinta e"></div><div class="cinta d"></div>
<div class="cantoneira tl"></div><div class="cantoneira tr"></div>
<div class="cantoneira bl"></div><div class="cantoneira br"></div>
<div class="fecho" style="top:16px"></div><div class="fecho" style="bottom:16px"></div>
<div class="adesivo oval" style="left:18px;top:120px;width:118px;height:66px;background:#2e7d6b;transform:rotate(-11deg)">KYOTO<small>JAPÃO</small></div>
<div class="adesivo redondo" style="right:16px;top:104px;width:92px;background:#3a6ea5;transform:rotate(9deg)">REYKJAVÍK<small>ISLÂNDIA</small></div>
<div class="adesivo oval" style="left:14px;bottom:96px;width:126px;height:64px;background:#c9932b;transform:rotate(7deg)">MARRAKESH<small>MARROCOS</small></div>
<div class="adesivo redondo" style="right:20px;bottom:82px;width:88px;background:#6b4e8e;transform:rotate(-8deg)">CUSCO<small>PERU</small></div>
<div class="adesivo oval" style="right:120px;top:56px;width:104px;height:52px;background:#2e5f74;transform:rotate(5deg)">HANOI<small>VIETNÃ</small></div>
<div class="destino-grande"><small>PRÓXIMO DESTINO</small><b id="destino">…</b><small id="datas"></small></div>
<div class="lista"><h2>✓ Lista colada na mala</h2><div id="checklist">abrindo a mala…</div></div>
</div>
</section>
<div class="coluna">
<section class="etiqueta" aria-label="Etiqueta de bagagem com o resumo">
<h2 id="etiqueta-destino">Bagagem</h2>
<div class="rota" id="rota">…</div>
<div class="barra"><i id="progresso-barra" style="width:0%"></i></div>
<div class="nota" id="progresso-texto"></div>
<div class="numeros">
<div class="numero"><b id="n-dias">–</b><span>dias p/ partir</span></div>
<div class="numero"><b id="n-feitas">–</b><span>tarefas feitas</span></div>
<div class="numero"><b id="n-lembretes">–</b><span>lembretes</span></div>
</div>
<h3 style="margin:16px 0 2px">Documentos na pochete</h3>
<div id="documentos"></div>
<div id="avisos"></div>
</section>
<section class="cartao" aria-label="Cartão de embarque dos lembretes">
<div class="topo"><span>✈ Cartão de embarque</span><span>Lembretes</span></div>
<div class="corpo" id="lembretes">…</div><div class="picote"></div>
<div class="corpo nota">7 dias antes, 1 dia antes e no dia de cada prazo — calculados aqui, sem sair da máquina.</div>
</section>
<section class="cartao" aria-label="Cartão de embarque do roteiro">
<div class="topo"><span>✈ Cartão de embarque</span><span>Roteiro</span></div>
<div class="corpo" id="roteiro">…</div><div class="picote"></div>
<div class="corpo nota">Itens fora do período da viagem vêm marcados em vermelho.</div>
</section>
</div>
<section class="alfandega">
<div class="carimbo">LOCAL</div>
<h2>Declaração da sua viagem</h2>
<p class="nota">Cole o JSON da viagem (destino, partida, retorno, referencia, tarefas,
documentos, roteiro) e aperte o botão: a mala se reorganiza na hora.
Preparação local rotulada — nada é reservado, comprado ou enviado.</p>
<textarea id="entrada" aria-label="JSON da viagem" spellcheck="false"></textarea>
<p><button id="preparar">Fechar a mala e preparar</button></p>
<div id="erro"></div>
</section>
</main>
<footer>ARA 691 prepara e lembra — não reserva nem compra nada. Confira as regras oficiais de documentos e visto do destino.</footer>
<script>
const esc=s=>String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const classeStatus=s=>s==='próxima'?'s-proxima':'s-'+s;
function mostrar(d){
 document.getElementById('destino').textContent=d.destino;
 document.getElementById('datas').textContent=d.partida+' → '+d.retorno;
 document.getElementById('etiqueta-destino').textContent=d.destino;
 document.getElementById('rota').textContent='partida '+d.partida+' · retorno '+d.retorno+' · hoje (referência) '+d.referencia;
 document.getElementById('progresso-barra').style.width=d.progresso_percentual+'%';
 document.getElementById('progresso-texto').textContent=d.progresso_percentual+'% da mala pronta ('+d.feitas+' de '+d.total_tarefas+' tarefas)';
 document.getElementById('n-dias').textContent=d.dias_ate_partida;
 document.getElementById('n-feitas').textContent=d.feitas+'/'+d.total_tarefas;
 document.getElementById('n-lembretes').textContent=d.total_lembretes;
 document.getElementById('checklist').innerHTML=d.checklist.map(t=>
  '<div class="tarefa"><span class="caixa">'+(t.feita?'✓':'')+'</span>'+
  '<span class="'+(t.feita?'feita-t':'')+'">'+esc(t.titulo)+'</span>'+
  '<span class="selo '+classeStatus(t.status)+'">'+esc(t.status)+'</span>'+
  '<span class="prazo">'+esc(t.categoria)+'<br>prazo '+t.prazo+'</span></div>').join('')
  ||'<p>Nenhuma tarefa na lista.</p>';
 const icone={ok:'✅',alerta_6_meses:'⚠️',vencido:'⛔'};
 document.getElementById('documentos').innerHTML=d.documentos.map(x=>
  '<div class="doc">'+(icone[x.status]||'')+' <b>'+esc(x.nome)+'</b> — validade '+x.validade+
  ' <span class="nota">('+esc(x.status)+')</span></div>').join('')||'<p class="nota">Nenhum documento declarado.</p>';
 document.getElementById('avisos').innerHTML=d.avisos.map(a=>'<div class="aviso">⚠️ '+esc(a)+'</div>').join('');
 document.getElementById('lembretes').innerHTML=d.lembretes.slice(0,8).map(l=>
  '<div class="lembrete"><b>'+l.data+'</b> — '+esc(l.titulo)+
  ' <span class="nota">('+(l.antecedencia_dias===0?'no dia do prazo':l.antecedencia_dias+' dia(s) antes')+')</span></div>').join('')
  +(d.lembretes.length>8?'<div class="nota">… e mais '+(d.lembretes.length-8)+' no JSON completo.</div>':'')
  ||'<p>Nenhum lembrete futuro.</p>';
 document.getElementById('roteiro').innerHTML=d.roteiro.map(dia=>
  '<div class="dia"><b>'+dia.data+'</b><br>'+dia.itens.map(i=>
   '<span class="'+(i.fora_do_periodo?'fora':'')+'">'+esc(i.titulo)+
   (i.local?' · '+esc(i.local):'')+(i.fora_do_periodo?' (fora do período!)':'')+'</span>').join('<br>')+'</div>').join('')
  ||'<p>Roteiro vazio.</p>';
}
fetch('/api/demo').then(r=>r.json()).then(mostrar)
 .catch(e=>{document.getElementById('checklist').textContent='não consegui abrir a mala: '+e});
document.getElementById('preparar').onclick=async()=>{
 const r=await fetch('/api/preparar',{method:'POST',
  headers:{'Content-Type':'application/json'},
  body:document.getElementById('entrada').value});
 const d=await r.json();
 document.getElementById('erro').innerHTML=d.erro?
  '<div class="aviso">⚠️ '+esc(d.erro)+'</div>':'';
 if(!d.erro) mostrar(d);
};
</script></body></html>
"##;
