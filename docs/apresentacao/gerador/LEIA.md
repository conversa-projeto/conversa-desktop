# Gerador da página dos recursos (`../recursos.html`)

- `dados.js`: os 222 recursos, por área e subgrupo, com o estado no Web, no Android e no Desktop e as notas. Estados: `s` Sim, `e` Em andamento, `p` Parcial, `t` Pronto (falta ligar ou testar), `n` Não, `x` não se aplica.
- `estado-desktop.json`: o estado do **Desktop** que está mudando agora, por cima do `dados.js`. É o único arquivo que os agentes mexem:
  - ao **começar** um item: `"ID": { "d": "e", "nota": "em andamento: o que está sendo feito" }`;
  - ao **terminar** sem build: `"ID": { "d": "t", "nota": "feito em AAAA-MM-DD (sem build): o que foi feito; falta compilar e testar" }`;
  - se **parou** por decisão ou por algo de fora: volte o estado de antes (`p` ou `n`) com a nota do motivo.
- Depois de mudar o JSON, gere a página: `node docs/apresentacao/gerador/gen.js` (na raiz do repositório). Ele confere que todo ID do doc 05 continua na página (`rows.json`).
- `decisoes.json`: as decisões e dúvidas que esperam o responsável (assunto, itens, o que decidir, onde está), na seção "Decisões e dúvidas pendentes" da página, antes da árvore.
- `modelo.html`: o visual (cores, legenda, "Como ler"); `gen.js`: monta a árvore, os selos com os ✅ e os pendentes, e o resumo.
