# 2026-11-13 · 36 · Etapa 3.14: o marcador da votação

- **Fluxo:** Mensagens (etapa 3)
- **Tipo:** código
- **Itens:** `TODO.md` 3.14 (as duas linhas); FC-315, MSG-20 (o provisório)
- **Branch:** `iron`
- **Commits:** (preencher) (o código, o teste e este registro); as marcas no `TODO.md` e este campo no seguinte

## Contexto
A bolha de votação (o `BolhaEnquete.vue` do web, MSG-20) chega na Etapa 7 (7.12). Até lá, a FC-315 pede que a mensagem tipo 8 nunca apareça vazia. Ela deve mostrar "📊 Votação" e "Abra a votação no web", para a pessoa saber onde votar.

Desde as bolhas da 3.4, o conteúdo tipo 8 já virava o marcador `Marcador::Votacao`, com o texto "📊 Votação" (o da prévia da lista, 2.6), em itálico. Faltava a segunda linha.

## O que foi feito
- **`telas/chat/ligacao.rs`, `texto_do_marcador`:** a votação tem duas linhas, "📊 Votação" e "Abra a votação no web", cada uma pelo `tr`.
- **`telas/chat/mod.rs`, `linhas_da_bolha`:** o marcador de mais de uma linha fica com uma linha da bolha para cada, as duas em itálico. Sem isso, a quebra ficaria dentro do itálico do Markdown.
- **`locales/pt-BR.json`:** o texto novo.
- A prévia da lista continua só com "📊 Votação" (o texto dela é outro, o da 2.6).

## Como foi verificado
- **Teste de unidade** (`telas/chat/mod.rs`), `o_marcador_de_duas_linhas_fica_com_duas_linhas_na_bolha`: as linhas e o Markdown.
- **`app/rust/tests/mensagens_do_chat.rs`**, `a_votacao_aparece_com_o_marcador_e_onde_votar` (**o Teste: "uma votação criada no web aparece com o marcador"**). A mensagem tem o conteúdo tipo 8, como o web cria (o id da enquete):
  - o Markdown da bolha tem as duas linhas;
  - no desenho da bolha, as duas linhas em itálico;
  - a bolha tem duas linhas de altura.
  - Passou 2 vezes seguidas.
- **A foto do grupo** (`fotos_do_chat`, ignorado) ganhou a votação da Carla: o marcador e "Abra a votação no web" embaixo, em itálico.
- **3 provocações pegas**, cada uma desfeita, com a data atualizada e o hash conferido:
  1. a votação sem onde votar;
  2. o marcador numa linha só;
  3. o texto fora do catálogo (pego pelo `textos_e_cores`).
  - O script das provocações vai em UTF-8 com BOM: sem ele, o PowerShell 5.1 lê o "📊" e os acentos errado, e o trecho não é achado.
- **`ferramentas/verificar.ps1`:** passou inteiro (a formatação, o *clippy*, a produção sem `unwrap`, os testes e o `cargo deny`):
  - 722 testes passaram (eram 720: os 2 novos), nenhum falhou e 7 ignorados;
  - os 3 avisos de adiado de sempre.

## Decisões
- **As duas linhas no marcador, e não um componente novo no form:** é provisório. A bolha de votação da 7.12 vai ter o form dela, com a pergunta, as opções e o voto.

## Pendências / próximos passos
- **A bolha de votação de verdade:** a 7.12 (FC-5xx, MSG-20 completo, com o WS 62).
- **Próximo:** a 3.15 ("Últimas" e os botões de rolagem).
