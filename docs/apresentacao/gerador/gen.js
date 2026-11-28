// Gera o recursos.html a partir do dados.js e confere que todo ID do doc 05 entrou.
const fs = require('fs');
const path = require('path');
const dados = require('./dados.js');
// Sem argumentos: grava ../recursos.html e confere contra o rows.json daqui.
const [saida = path.join(__dirname, '..', 'recursos.html'), rowsPath = path.join(__dirname, 'rows.json')] = process.argv.slice(2);

// O estado do Desktop que está mudando agora (os agentes mexem só aqui): { "ID": { "d": "e", "nota": "..." } }.
const sobre = JSON.parse(fs.readFileSync(path.join(__dirname, 'estado-desktop.json'), 'utf8'));
for (const g of dados) for (const s of g.sub) for (const i of s.itens) {
  const o = sobre[i.id];
  if (o) { i.d = o.d; if (o.nota !== undefined) i.n = { ...i.n, d: o.nota }; }
}

const EST = {
  s: { ic: '✅', nome: 'Sim', cls: 'sim' },
  e: { ic: '🔧', nome: 'Em andamento', cls: 'andamento' },
  p: { ic: '🟡', nome: 'Parcial', cls: 'parcial' },
  t: { ic: '⏳', nome: 'Pronto, falta ligar ou testar', cls: 'pronto' },
  n: { ic: '❌', nome: 'Não', cls: 'nao' },
  x: { ic: '—', nome: 'Não se aplica', cls: 'na' },
};
const COL = [['w', 'Web'], ['a', 'Android'], ['d', 'Desktop']];
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

// Conferência: todos os IDs do doc 05 (178 + DSK-01..41) aparecem.
const ids = new Set();
let total = 0;
for (const g of dados) for (const s of g.sub) for (const i of s.itens) { ids.add(i.id); total++;
  for (const [k] of COL) if (!EST[i[k]]) throw new Error('estado inválido em ' + i.id); }
if (rowsPath) {
  const rows = JSON.parse(fs.readFileSync(rowsPath, 'utf8'));
  const esperados = new Set(rows.map((r) => r[0]).filter((x) => /^[A-Z]{3}-\d+$/.test(x)));
  const faltam = [...esperados].filter((x) => !ids.has(x));
  if (faltam.length) throw new Error('faltam: ' + faltam.join(', '));
  console.error('IDs do doc 05:', esperados.size, '· linhas na página:', total, '· IDs distintos:', ids.size);
}

const conta = (itens) => {
  const c = {}; for (const [k] of COL) { c[k] = { s: 0, e: 0, p: 0, t: 0, n: 0, x: 0 }; }
  for (const i of itens) for (const [k] of COL) c[k][i[k]]++;
  return c;
};
const todos = dados.flatMap((g) => g.sub.flatMap((s) => s.itens));
const geral = conta(todos);
const nGrupos = dados.length, nSub = dados.reduce((a, g) => a + g.sub.length, 0);

const selos = (c) => COL.map(([k, nome]) =>
  { const pend = c[k].e + c[k].p + c[k].t + c[k].n; const dica = `${nome}: ${c[k].s} com ✅; ${pend} pendentes (🔧 ${c[k].e}, 🟡 ${c[k].p}, ⏳ ${c[k].t}, ❌ ${c[k].n}); não se aplica: ${c[k].x}`;
    return `<span class="selo" title="${esc(dica)}"><span class="selo-col">${nome}</span> ✅ ${c[k].s}<span class="sep">·</span><span class="pend${pend ? '' : ' zero'}">${pend} ${pend === 1 ? 'pendente' : 'pendentes'}</span></span>`; }).join('');

const celula = (i, k, nomeCol) => {
  const e = EST[i[k]];
  const nota = i.n[k] ? ` — ${i.n[k]}` : '';
  return `<div class="cel ${e.cls}" role="cell" title="${esc(nomeCol + ': ' + e.nome + nota)}"><span class="ic" aria-hidden="true">${e.ic}</span><span class="sr">${esc(nomeCol + ': ' + e.nome)}</span></div>`;
};
const linha = (i) => {
  const notas = COL.filter(([k]) => i.n[k]).map(([k, nome]) =>
    `<span class="nota"><b>${nome}:</b> ${esc(i.n[k])}</span>`).join('');
  const busca = (i.nome + ' ' + i.id + ' ' + COL.map(([k]) => i.n[k] || '').join(' ')).toLowerCase();
  return `<div class="linha" role="row" data-busca="${esc(busca)}">
<div class="nome" role="cell"><span class="titulo">${esc(i.nome)}</span> <span class="id">${esc(i.id)}</span>${notas ? `<span class="notas">${notas}</span>` : ''}</div>
${COL.map(([k, nome]) => celula(i, k, nome)).join('')}
</div>`;
};

let arvore = '';
for (const g of dados) {
  const itensG = g.sub.flatMap((s) => s.itens);
  arvore += `<details class="grupo" open><summary><span class="seta" aria-hidden="true"></span><span class="gnome">${esc(g.nome)}</span><span class="qtd">${itensG.length} recursos</span><span class="selos">${selos(conta(itensG))}</span></summary>\n`;
  for (const s of g.sub) {
    arvore += `<details class="sub" open><summary><span class="seta" aria-hidden="true"></span><span class="snome">${esc(s.nome)}</span><span class="qtd">${s.itens.length}</span><span class="selos">${selos(conta(s.itens))}</span></summary>\n<div class="tabela" role="table">\n${s.itens.map(linha).join('\n')}\n</div></details>\n`;
  }
  arvore += `</details>\n`;
}

const resumo = `<table class="resumo"><thead><tr><th scope="col">Estado</th>${COL.map(([, n]) => `<th scope="col">${n}</th>`).join('')}</tr></thead><tbody>
${['s', 'e', 'p', 't', 'n', 'x'].map((e) => `<tr><th scope="row"><span class="ic">${EST[e].ic}</span> ${EST[e].nome}</th>${COL.map(([k]) => `<td class="${EST[e].cls}">${geral[k][e]}</td>`).join('')}</tr>`).join('\n')}
<tr class="total"><th scope="row">Total</th>${COL.map(() => `<td>${total}</td>`).join('')}</tr>
</tbody></table>`;

const decisoes = JSON.parse(fs.readFileSync(path.join(__dirname, 'decisoes.json'), 'utf8'));
const secaoDecisoes = `<section class="decisoes"><h2>Decisões e dúvidas pendentes (${decisoes.length})</h2>
<table class="tab-decisoes"><thead><tr><th scope="col">Assunto</th><th scope="col">Itens</th><th scope="col">O que decidir</th><th scope="col">Onde está</th></tr></thead><tbody>
${decisoes.map((d) => `<tr><th scope="row">${esc(d.tema)}</th><td>${esc(d.itens)}</td><td>${esc(d.pergunta)}</td><td><code>${esc(d.registro)}</code></td></tr>`).join('\n')}
</tbody></table></section>`;

const modelo = fs.readFileSync(path.join(__dirname, 'modelo.html'), 'utf8');
if (!modelo.includes('{{DECISOES}}')) throw new Error('o modelo não tem o {{DECISOES}}');
const html = modelo
  .replace('{{DECISOES}}', secaoDecisoes)
  .replace('{{RESUMO}}', resumo)
  .replace('{{ARVORE}}', arvore)
  .replace(/{{TOTAL}}/g, String(total))
  .replace(/{{GRUPOS}}/g, String(nGrupos))
  .replace(/{{SUB}}/g, String(nSub))
  .replace(/{{IDS}}/g, String(ids.size));
fs.writeFileSync(saida, html, 'utf8');
console.error('grupos', nGrupos, 'subgrupos', nSub);
for (const [k, n] of COL) console.error(n, JSON.stringify(geral[k]));
