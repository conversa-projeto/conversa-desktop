# 2026-11-26 · 42 · Etapa 7.15: a bolha da votação

- **Fluxo:** Ações sobre mensagens (etapa 7)
- **Tipo:** código
- **Itens:** `TODO.md` 7.15 (linhas 2 a 4; a 3.14 sai); FC-516; MSG-20
- **Branch:** `lote/2026-11-26-r9-a` (rodada 9, lote A; sai da `iron` em `6eb12b2`)
- **Commits:** `PREENCHER` (o código, com a 7.16 e o registro `2026-11-26-43`); as marcas no `TODO.md` e o fecho no registro `2026-11-26-44`

## Contexto
A parte de dados da votação entrou na rajada 1 (registro `2026-11-24-72`, juntado no `2026-11-26-09`): o `EnquetesRepositorio` no `SyncManager` (as leituras juntadas, votar, encerrar, a data final, criar e o WS 62 relendo a que foi lida) e as regras do `Enquetes.kt` e do `prazoEnquete.ts` no `conversa-modelo` (`enquete.rs`). Faltava a tela: até aqui a mensagem tipo 8 mostrava o marcador da 3.14 ("📊 Votação" e "Abra a votação no web").

A referência é o `BolhaEnquete.vue` do web (com o `prazoEnquete.ts` e, na oculta revelada, o `EnqueteResumo.vue`).

## O que foi feito
- **`app/forms/chat/chat.json`:** a bolha de cada lado (`pnlEnqueteOutro` na linha e `pnlEnquetePropria` na `lytLinhaPropria`, antes das pastas e da coluna do status), no modelo da linha da `lstMensagens`: "Carregando votação..." (ou o erro), a pergunta, a situação, o lugar das opções com a linha modelo escondida (`pnlOpcaoEnquete…`: o marcador com o ✓, o texto que quebra, a contagem, a barra e os nomes), o erro, "N pessoas votaram", as ações de quem criou (`btnPrazoEnquete…` e `btnEncerrarEnquete…`, com o divisor) e a hora. O `tmrPrazoEnquete` (um tiro só) refaz a bolha na hora da data final. Tudo com as classes do Aylis e os nomes da paleta; a bolha tem os 288 do `w-72` do web.
- **`app/themes/conversa-claro.json`:** os estilos `Panel.opcao_enquete` (o realce do mouse e do foco), `Panel.opcao_enquete_encerrada` (sem realce), `Panel.marca_enquete`, `…_marcada`, `…_multipla` e `…_multipla_marcada` (redondo na única, quadrado na múltipla, cheio na marcada), `ProgressBar.barra_enquete` e `Button.acao_da_enquete` e `…_perigo`. Só nomes da paleta (nada novo em `docs/design/cores.md`).
- **`app/forms/chat/prazo_votacao.json` (novo, `frmPrazoVotacao`) e `app/rust/src/forms/chat/prazo_votacao.rs`:** a janela "Data final" (a data, a hora, o erro do web, "Tirar data", "Cancelar" e "Salvar"), modal como a "Agendar mensagem" (7.24); o Esc fecha. No web o "Definir data final" abre os campos dentro da bolha; aqui a linha da `VirtualList` não tem campo de data, e a janela faz o mesmo.
- **`app/rust/src/telas/chat/enquete.rs` (novo):**
  - as regras da tela, com teste: `bolha_da_enquete` (a pergunta com o 📊, "Escolha uma opção"/"Escolha uma ou mais opções" com o "· encerra hoje 18:00", "🔒 Votação encerrada" com o momento, cada opção com a contagem, a barra sobre quem votou, os nomes, a dica "Ninguém votou ainda", o 🏆 da mais votada da encerrada, os botões só de quem pode e só na aberta), `estilo_do_marcador`, `resumo_da_enquete` (a oculta revelada), `proximo_prazo`, `texto_do_prazo`, `texto_do_total` e `texto_do_erro_do_prazo` (os textos do web);
  - a bolha (`preencher_a_bolha`): a votação vem do repositório; sem ela, o pedido vai uma vez (`abrir`) e a falha vira o erro da bolha. As linhas das opções são cópias da linha modelo (o jeito das respostas da postagem, `copias_das_respostas` e `peca_da_copia`); a primeira linha da opção cresce com o texto que quebra;
  - votar (o clique, o Enter ou o Espaço na opção) manda a lista inteira (`votos_ao_tocar`); a encerrada e a que tem um pedido no ar não votam; encerrar pede a confirmação de perigo do web ("Encerrar votação", "Depois de encerrada, ninguém vota mais e o resultado fica como está.", "Encerrar"); a data final pela janela; o erro do servidor (ou o padrão do web) fica na bolha e sai no próximo pedido;
  - `acompanhar`: a ponte do chat assina as votações do repositório e refaz só as linhas das que mudaram (o WS 62 e as respostas), e arma o `tmrPrazoEnquete` para a próxima data final das abertas (o servidor não avisa quando o prazo passa; W `useAgora`);
  - a oculta revelada (3.6) mostra o resumo (W `EnqueteResumo.vue`): "📊 pergunta", "Votação encerrada" e cada opção com a contagem.
- **`app/rust/src/telas/chat/ligacao.rs`:** as bolhas da votação na lista das bolhas da linha; a votação (`TipoExibicao::Enquete`) escolhe a bolha dela; a oculta revelada pega o resumo; o `abrir` liga o `enquete::acompanhar`; o `fechar` fecha a janela da data final. O marcador da votação fica só "📊 Votação" (o "Abra a votação no web" sai do catálogo).
- **`app/rust/tests/mensagens_do_chat.rs`:** sai o `a_votacao_aparece_com_o_marcador_e_onde_votar` da 3.14 (a bolha substitui o marcador; o teste novo está no `votacao_no_chat.rs`).
- **`app/locales/pt-BR.json`:** os textos do web da bolha e da janela.
- O gerado (`app/rust/generated/`, `app/code-sync.json`) e os ícones novos no `app/assets/icons/material.txt` (o gerador acrescentou também os que o código já usava e faltavam na lista).

## Como foi verificado
- `app/rust/src/telas/chat/enquete.rs`, 8 testes de unidade (a aberta, a múltipla e a data, a encerrada, o prazo vencido e o empate, o marcador, o resumo, o próximo prazo e os textos).
- `app/rust/tests/votacao_no_chat.rs` (sem janela, com o servidor que guarda as votações e responde como o `src/enquetes.ts`): votar na única e na múltipla (a lista inteira, a troca e o tirar), o WS 62 e o erro do servidor na bolha, encerrar com a confirmação (o cadeado, o 🏆, a encerrada não vota), a data final pela janela (a sugestão, o erro, o `PATCH` com o instante em UTC, o "· encerra" e o prazo vencido com o relógio da tela), "Tirar data" (`null`) e a oculta revelada com o resumo.
- As provocações, as fotos e a bateria estão no registro `2026-11-26-44`.

## Decisões
- **A data final numa janela**, não dentro da bolha: a linha da `VirtualList` é uma cópia do modelo, e o campo de data do Aylis (o `DateEdit` e o `TimeEdit`) dentro dela teria de viver entre as cópias. A janela tem os mesmos textos e regras do web.
- **A contagem fica à direita da primeira linha do texto**, como no web; a altura da primeira linha da opção é a do texto quebrado na largura que sobra (o código mede, porque o `auto_size` do Aylis soma só os encaixados em cima e embaixo).
- **O voto aparece com a resposta do servidor** (o web também espera; o Kotlin também).
- **O resumo da oculta é texto**, uma linha por parte, no `Markdown` dela (o "Pizza — 1" no lugar das duas colunas do web).

## Pendências / próximos passos
- ⚠️ 👤 votar no desktop e conferir no web (e o contrário), com as contas de teste: espera o responsável.
