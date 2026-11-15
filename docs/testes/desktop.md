# Matriz de testes manuais do desktop (FC-957)

A conferência à mão do cliente desktop em Windows de verdade: o que os testes sem janela não provam (o Windows, a escala, os monitores, a suspensão, a rede, o celular). Criada na Etapa 5 (TODO Q.4, registro `2026-11-15-38`); o preenchimento é 👤, com o responsável, e a matriz tem de estar preenchida **antes do corte** (TODO 7.6): critérios 4, 5 e 7 do doc 07 §8.

## Como preencher

- Uma linha por cenário. **Data** em `AAAA-MM-DD`; **Quem**, o nome de quem conferiu; **Resultado**, ✅ (passou), ❌ (falhou) ou ⚠️ (passou com ressalva), com uma nota curta e, se houver, o registro do histórico ou a FC aberta.
- A versão do app (o commit da `iron`) e a do Windows (a *build*, `winver`) vão na nota.
- Com o servidor de desenvolvimento e as contas de teste (`docs/desenvolvimento/servidor-de-dev.md`); o outro lado no web. O celular é o do responsável (as linhas da regra D14).
- **Avisar antes** do que parece ação real: o Explorer reiniciado (a barra some por alguns segundos), o `docker stop api` (o servidor de desenvolvimento é compartilhado) e as linhas que mandam mensagem para outra conta.
- Uma linha que falha vira uma FC no doc 06 (ou uma linha no `TODO.md`) e é conferida de novo depois da correção (uma linha nova na tabela, com a data nova).

## A matriz

| # | Cenário | O que conferir | Critério (doc 07 §8) e TODO | O automático que já cobre a lógica | Data | Quem | Resultado |
|---|---|---|---|---|---|---|---|
| 1 | Windows 10 | instalar ou abrir, entrar, abrir uma conversa, mandar e receber, o toast e o som, a bandeja, sair | 7 · Q.4 | a bateria do `verificar.ps1` (no Windows 11 da máquina de desenvolvimento) | | | |
| 2 | Windows 11 | o mesmo da linha 1 | 7 · Q.4 | idem | | | |
| 3 | Escala 100% | a janela, a lista, o chat, os toasts e os diálogos sem corte nem borrão | 7 · 1.17 | `base_da_janela.rs` (o manifesto *PerMonitorV2*) | | | |
| 4 | Escala 125% | o mesmo da linha 3 | 7 · 1.17 | idem | | | |
| 5 | Escala 150% | o mesmo da linha 3 | 7 · 1.17 | idem | | | |
| 6 | Escala 200% | o mesmo da linha 3 | 7 · 1.17 | idem | | | |
| 7 | Vários monitores | arrastar a janela entre um monitor a 100% e outro a 150% mantém o tamanho certo; a posição volta ao reabrir; com o monitor desligado, a janela abre no que ficou | 7 · 1.17 (a linha 👤 de dois monitores) | `remember_placement` do Aylis (a posição de um monitor que sumiu é descartada; teste do 1.17) | | | |
| 8 | Suspender (regra D14 com o celular) | suspender o PC com o app aberto: o celular recebe o push da mensagem nova; ao retomar, o desktop reconecta sozinho e recupera tudo sem duplicar | 4 e 5 · 2.17 (a linha ⚠️ 👤 do celular), 7.6 | `conversa-dados/tests/regra_d14.rs`, `eventos_do_sistema.rs`; `app/rust/tests/toasts.rs` `com_o_socket_fechado_pela_regra_d14_o_polling_traz_o_toast_e_o_som_e_o_nao_perturbe_cala` | | | |
| 9 | Bloquear a sessão (regra D14 com o celular) | bloquear o Windows (Win+L): o celular recebe o push; o desktop, pelo *polling*, mostra o toast; ao desbloquear, reabre o socket e ressincroniza sem duplicar | 5 · 2.17, 7.6 | idem | | | |
| 10 | Parado há 10 min (regra D14 com o celular) | sem mexer no PC por 10 min, com o app na bandeja: o celular volta a receber push; a primeira entrada reabre o socket | 5 · 2.17, 7.6 | `regra_d14.rs` (o relógio controlado) | | | |
| 11 | Servidor fora | `docker stop api` (avisar antes): a faixa "Conexão em tempo real indisponível" em ~5 s, o *polling* de 8 s; ao voltar, a faixa some e a lista ressincroniza | 4 · 2.18 (a linha ⚠️ 👤) | `conversa-dados/tests/sem_tempo_real.rs`, `app/rust/tests/sem_tempo_real.rs` | | | |
| 12 | Troca de rede | trocar de Wi-Fi para cabo (ou ligar e desligar a VPN) com uma conversa aberta: reconecta sozinho, sem mensagem duplicada nem perdida | 4 · 1.15, 1.18 | `conversa-dados/tests/tempo_real.rs`, `eventos_do_sistema.rs` (a rede que volta reabre na hora) | | | |
| 13 | Instalação limpa | ⛔ o instalador é o FC-909 (Etapa 9): até lá, **pendente**. Quando houver: instalar num Windows sem o app, abrir, o AUMID e o `conversa://` registrados, o toast com o nome e o ícone certos, desinstalar sem sobras | 7 · 9.2 (FC-909) | — | | | |
| 14 | Explorer reiniciado | reiniciar o Explorer (avisar antes): o ícone da bandeja volta, com a dica e o selo das não lidas | 7 · 2.19 (a linha ⚠️) | o `tray-icon` do Aylis trata o `TaskbarCreated` (conferido no código, 2.19) | | | |
| 15 | Duas instâncias | abrir o app de novo com ele aberto: a janela que já estava vem para a frente e a segunda sai; o `conversa://conversa/<id>` com o app aberto abre a conversa na mesma janela | 7 · 1.17, 5.8 | `app/rust/tests/instancia_unica.rs`, `crates/conversa-sistema/tests/instancia.rs`, `app/rust/tests/protocolo_conversa.rs` | | | |
