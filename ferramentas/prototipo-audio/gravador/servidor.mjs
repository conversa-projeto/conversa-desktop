// Protótipo P4 (TODO 0.8): serve a pagina.html em http://127.0.0.1:8765/ e grava o que ela manda em
// ../amostras/, com nomes fixos (o pedido só escolhe o tipo). Sai sozinho no fim ou em 3 minutos.
// Uso: node ferramentas/prototipo-audio/gravador/servidor.mjs
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = path.dirname(fileURLToPath(import.meta.url));
const pasta = path.join(aqui, '..', 'amostras');
const nomes = { webm: 'web-chromium.webm', ogg: 'web-chromium.ogg' };
const LIMITE = 2 * 1024 * 1024;

const servidor = http.createServer((pedido, resposta) => {
  const url = new URL(pedido.url, 'http://127.0.0.1');
  if (pedido.method === 'GET' && url.pathname === '/') {
    resposta.writeHead(200, { 'content-type': 'text/html; charset=utf-8' });
    resposta.end(fs.readFileSync(path.join(aqui, 'pagina.html')));
    return;
  }
  const nome = nomes[url.searchParams.get('tipo')];
  if (pedido.method === 'POST' && url.pathname === '/salvar' && nome) {
    const partes = [];
    let tamanho = 0;
    pedido.on('data', (parte) => {
      tamanho += parte.length;
      if (tamanho > LIMITE) pedido.destroy();
      else partes.push(parte);
    });
    pedido.on('end', () => {
      fs.mkdirSync(pasta, { recursive: true });
      const arquivo = path.join(pasta, nome);
      fs.writeFileSync(arquivo, Buffer.concat(partes));
      console.log(`gravado ${nome} (${tamanho} bytes)`);
      resposta.end('ok');
    });
    return;
  }
  if (pedido.method === 'POST' && url.pathname === '/fim') {
    resposta.end('ok');
    console.log('fim');
    servidor.close();
    return;
  }
  resposta.writeHead(404);
  resposta.end();
});

servidor.listen(8765, '127.0.0.1', () => console.log('gravador em http://127.0.0.1:8765/'));
setTimeout(() => {
  console.log('tempo esgotado');
  process.exit(1);
}, 180_000).unref();
