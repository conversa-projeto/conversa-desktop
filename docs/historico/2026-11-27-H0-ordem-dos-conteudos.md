# 2026-11-27 · H0 · Os conteúdos da bolha na ordem, intercalados

- **Fluxo:** Mensagens (etapa 3); toca também Anexos e mídia (etapa 4)
- **Tipo:** correção
- **Itens:** MSG-07 (a bolha padrão), ANX-04 (as imagens na bolha); W `BolhaPadrao.vue`, `MessageContent.vue`
- **Branch:** `iron`
- **Commits:** (preencher)

## Contexto
O responsável viu, testando o app, que a mensagem com vários conteúdos (a `mensagem_conteudo`, cada um com a sua `ordem`) aparecia misturada: o desktop juntava todos os textos numa bolha só, em cima ("MENSAGEM 1\nMENSAGEM"), e punha todos os anexos embaixo. Os exemplos do banco de desenvolvimento: a mensagem 23, [imagem, "Algo aqui", imagem], e a 24, ["MENSAGEM 1", imagem, "MENSAGEM", imagem]. O web mostra os conteúdos um depois do outro, na ordem.

## O que foi feito
- `app/rust/src/telas/chat/midia.rs`: a peça nova `PecaDaBolha::Texto` (um trecho de texto entre as peças) e o `bolha_na_ordem`, que ordena os conteúdos pelo `ordem` e, quando algum texto vem depois de uma imagem ou de um arquivo, põe tudo nas peças, na ordem: cada trecho de texto seguido vira um bloco entre elas. Sem texto depois de peça (o caso comum, a legenda em cima), o resultado é o mesmo do `bolha_com_midia` de antes. O `bolha_com_midia` fica como estava para a citação.
- `app/forms/chat/chat.json`: o `Markdown` `mdTrechoPropria`/`mdTrechoOutro` no fim da peça (`lytPecaPropria`/`lytPecaOutro`), escondido, com as propriedades do texto da bolha. Cada cópia da peça mostra a imagem, o arquivo, o vídeo ou o trecho. Gerado com o `aylis-tool generate` (o `chat_chat.rs` gerado e o `code-sync.json`).
- `app/rust/src/telas/chat/miniaturas.rs`: o preenchimento das peças mostra o trecho na cópia (com o `on_link` e o Shift+F10 ligados no código, porque os eventos do JSON não vão na cópia) e o esconde nas outras.
- `app/rust/src/telas/chat/ligacao.rs`: a bolha padrão usa o `bolha_na_ordem` (também a que tem áudio, sem os áudios).
- `app/rust/src/telas/chat/copiar.rs`: o "Copiar" pelo clique direito e a seleção também nos trechos.
- Os outros tipos de bolha (só imagem, figurinha, código, emoji, citação, oculta, votação, chamada) não mudaram.

## Como foi verificado
- `cargo build -p conversa` (com o `CARGO_TARGET_DIR` em `%USERPROFILE%\.aylis\target-ensaio`, para não travar o app aberto).
- Teste novo sem janela, `app/rust/tests/ordem_dos_conteudos.rs`, com o servidor falso: a do Bruno [imagem, "Algo aqui", imagem] e a minha ["MENSAGEM 1", imagem, "MENSAGEM", imagem] mostram os blocos nessa ordem, cada um embaixo do de antes.
- Teste de unidade no `midia.rs` (`a_bolha_na_ordem_intercala_o_texto_e_as_pecas`): os dois casos, os conteúdos fora da ordem, o texto em branco e o texto só antes das peças (igual ao de antes).
- **Provocação:** com a bolha voltando ao `bolha_com_midia`, o teste falhou (`[Texto("Algo aqui"), Imagem, Imagem]`); restaurado da cópia, a data atualizada e o hash conferido, passou de novo.
- Os testes do chat que tocam a bolha: `--lib telas::chat` (132), `chat`, `imagens_no_chat`, `audio_no_chat`, `citacao_recursiva`, `copiar`, `video_no_chat`, `baixar_arquivos`, `html_isolado`, `midia_so_ao_clicar`, `mensagens_do_chat`, `envio_de_anexos`, `visualizador_office`, `responder`, `encaminhar`.
- Dois testes ajustados ao comportamento novo: o `copiar.rs` procura o texto também nos trechos (a foto dele tem a legenda com `ordem` 9 depois da imagem, com `ordem` 4, e agora a legenda aparece embaixo da imagem, e o "Copiar" nela continua copiando a legenda); no `mensagens_do_chat.rs` (`as_bolhas_mostram_o_texto_como_foi_escrito`), a legenda passa a vir antes da imagem (`ordem` 1 e 2), como o web e o desktop enviam, para o teste continuar medindo o texto da bolha.

## Decisões
- A ordem é a do `ordem` (o web ordena assim nos outros lugares, como o `ChatDaChamada.vue`).
- Só a mensagem intercalada usa os trechos. A de texto em cima e peças embaixo continua no `Markdown` da bolha: a hora ao lado do texto curto, o realce dos blocos e as menções seguem iguais.

## Pendências / próximos passos
- No trecho não há as menções clicáveis nem o toque em bloco de código (o `on_span_click` e o `on_code_toggle` do texto da bolha). Os *links* abrem.
- O teste manual com as mensagens 23 e 24 do servidor de desenvolvimento fica com o responsável.
