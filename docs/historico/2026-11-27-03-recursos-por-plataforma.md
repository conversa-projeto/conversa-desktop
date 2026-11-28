# 2026-11-27 · 03 · Página dos recursos por plataforma para a apresentação

- **Fluxo:** Planejamento e documentação
- **Tipo:** documentação
- **Itens:** os 178 IDs do doc 03 (AUT, CON, MSG, ENV, ANX, PES, CHA, SIP, NOT, PRE, ATV, CFG, GER), DSK-01 a DSK-41 do doc 05, FC-910
- **Branch:** `iron`
- **Commits:** `e43c968` (a página); os pendentes nos selos no commit seguinte

## Contexto
O responsável vai apresentar o projeto e pediu uma página HTML estática, de um arquivo só e sem rede, com todos os recursos do Conversa numa árvore e três colunas (Web, Android, Desktop) dizendo onde cada recurso existe.

## O que foi feito
- **`docs/apresentacao/recursos.html`** (pasta nova): o cabeçalho com a data e o resumo das contagens por coluna, a legenda (✅ Sim, 🟡 Parcial, ⏳ Pronto, falta ligar ou testar, ❌ Não, — não se aplica), "Abrir tudo", "Fechar tudo" e o filtro pelo nome ou pelo ID (JavaScript embutido, sem rede), a árvore em `<details>` com a contagem de ✅ de cada coluna em cada área e subgrupo, a nota do que falta embaixo do nome e na dica da célula, o "Como ler" e as fontes. Modo claro e escuro pelo `prefers-color-scheme`.
- **222 linhas** em **13 áreas** e **34 subgrupos**: os 219 IDs (178 do web e 41 DSK), o `DSK-28` partido em três (protocolo, Jump List, atalho do Menu Iniciar) e o `FC-910` (Linux e macOS).
- **Contagens** (Sim / Parcial / Pronto / Não / não se aplica):
  - Web: 176 / 4 / 0 / 2 / 40;
  - Android: 150 / 5 / 3 / 20 / 44;
  - Desktop: 150 / 25 / 15 / 31 / 1.
- A página foi gerada por um script fora do repositório (os dados num arquivo JavaScript), que confere que todo ID do doc 05 entrou.
- **Os pendentes nos selos** (pedido do responsável, depois do primeiro envio): cada selo de área e de subgrupo diz, por coluna, os ✅ e os pendentes (🟡 + ⏳ + ❌; o "não se aplica" não conta), o número em âmbar e cinza quando é zero; a dica separa os pendentes por tipo, e o "Como ler" explica a conta. Desktop no total: 71 pendentes; Android, 28; Web, 6.

## Como foi verificado
- O gerador conferiu os 219 IDs do doc 05 contra a página.
- Capturas pelo Edge sem janela (1280 px) nos modos claro e escuro: a árvore, os selos, as cores e as notas.
- A coluna Desktop segue o `TODO.md` (o "Estado em 2026-11-27" e as marcas), não a coluna "Desktop hoje" do doc 05, que ficou na revisão de 2026-11-15; as dúvidas foram conferidas no código (`app/rust/src/telas/`, `app/forms/`, `crates/`). O Android, pela coluna Kotlin do doc 05 e pelo `TODO.md` da `reescrita` (`0c22e37`); o web, pelo doc 03 e pelo doc 08.

## Decisões
- **✅ no desktop** = a tela existe e os testes automáticos passam com o servidor falso; a conferência à mão (👤/⚠️) ainda espera o responsável na maior parte, e a página diz isso no "Como ler".
- **⏳** = feito, mas esperando algo de fora: a mídia da chamada atrás da feature `nativa` (desligada), o NSIS, o certificado, um servidor de IA ou o transcritor.
- O que existe só no núcleo, sem tela, ficou 🟡 com a nota.

## Pendências / próximos passos
- **Fontes que discordam:**
  - **A foto na lista de conversas e no cabeçalho do chat (CON-01, CON-09, CON-15):** o `TODO.md` dá as seções como feitas, mas o código mostra só a inicial ou o emoji (`telas/conversas/ligacao.rs`: "A foto chega na Etapa 4"; `set_foto` não é chamado na lista nem no cabeçalho). Ficaram 🟡.
  - **A coluna "Desktop hoje" do doc 05** está atrasada (por exemplo, AUT-06 a AUT-10, MSG-06, ENV-17 e as Configurações ainda ⬜ lá, feitos no `TODO.md`): a revisão do doc 05 fica para o fecho das etapas.
  - **CON-08 no web:** o web mostra "Remover" para os outros membros, e o servidor sempre recusa (S15): Parcial nas três colunas.
  - **CON-10 no web:** a janela separada tem os botões de ligar sem funcionar e pode tocar o som duas vezes (doc 03 §7.5): Parcial.
  - **ANX-01 e ANX-15 no web:** a fila de anexos foi substituída pelo campo rico, e a janela de prévia ficou sem gatilho.
- Atualizar a página quando a mídia da chamada for ligada e quando o doc 05 for revisto.
