# 2026-11-15 · 52 · Etapa 8.2: as Configurações

- **Fluxo:** Atividades, pesquisa, perfil e configurações (etapa 8)
- **Tipo:** código
- **Itens:** `TODO.md` 8.2 (e o que esperava esta tela: 1.13, 2.17, 2.22, 4.6, 5.7; a 7.30 continua ⛔); FC-804; CFG-01; DSK-12 (o Ctrl+,)
- **Branch:** `lote/2026-11-15-r6-b` (da `iron`, `4995569`; rodada 6, lote B)
- **Commits:** _(preencher)_ (o começo do código entrou nos *wips* `f872b3b`, `0d817ac` e `263ba5a`, das pausas da rodada 6)

## Contexto
No web, as Configurações são o `ProfileSettingsModal.vue`, que o `f351190` reorganizou em **menus com sub-abas**: à esquerda, "Configurações / Preferências da conta" e os menus ("Conta", "Aparência", "Notificações e sons", "Chamadas e dispositivos" e, para quem administra, "Sistema" e "Pessoas"); à direita, o título do menu, a descrição da aba, as sub-abas (quando o menu tem mais de uma) e o conteúdo. Cada aba some sem a permissão dela: as de uso pelo `auth.pode` (tudo pode antes de as permissões chegarem) e as de administração pelo `auth.temPermissao` (só depois de chegarem). Quando a aba aberta perde a permissão, o web volta ao Perfil.

O Kotlin tem o mesmo no `feature/config` (`ConfiguracoesTela.kt`, `SubTela.kt`).

O desktop tinha a seção Configurações da barra (2.1) só com o "Em desenvolvimento" (o `estConfiguracoes` do `principal.json`) e o "Sair da conta". Várias linhas já feitas esperavam esta tela:
- **1.13:** a aba "Servidor" com o assistente da primeira execução (`frmServidor`);
- **2.17:** o aviso da regra D14 ("Com o Conversa aberto e em uso neste computador, o celular não recebe notificações");
- **2.22:** o texto da Privacidade ("…ausente quando ele está escondido ou parado há 30 segundos…");
- **4.6:** o botão "Limpar cache" (o `Nucleo::limpar_cache` já existia);
- **5.7:** a opção "Iniciar com o Windows" na aba Inicialização (o `iniciar_com_o_windows` do `conversa-sistema` já existia);
- **7.30:** a chave "Sugerir a continuação ao digitar" na Privacidade, que ainda não existe (a 7.30 não foi feita).

## O que foi feito
- **O form `frmConfiguracoes`** (`app/forms/configuracoes/configuracoes.json`, novo; registrado no `app/Conversa.aylisproj` sem criação automática):
  - **à esquerda** (`pnlMenuConfiguracoes`): "Configurações" e "Preferências da conta" (os do web), "Pessoal" com os menus Conta, Aparência, Notificações e sons, Chamadas e dispositivos, Inicialização, Servidor, Registro do app e Sobre, e "Administração" com Sistema e Pessoas. Os menus são botões marcáveis de um grupo só (`group_index`), com o estilo novo `Button.menu_configuracoes`;
  - **à direita** (`lytLadoConfiguracoes`): o título do menu, a descrição da aba (as do web, acentuadas) e as sub-abas (`Button.subaba_configuracoes`), que só aparecem quando o menu tem mais de uma (Conta: Perfil e Privacidade; Chamadas e dispositivos: Qualidade, Sessão e periféricos e Ramal SIP);
  - **o conteúdo:** as abas que já têm tela (abaixo) e, nas outras, o "Em desenvolvimento" (`estAbaEmDesenvolvimento`), com o lugar, o título e a descrição do web, sem inventar o conteúdo: Perfil (8.7), Tema (8.13), Qualidade (8.14), Sessão e periféricos (8.20), Ramal SIP (9.x), Registro do app (8.3, o bloco seguinte), Sobre (8.10), Sistema (8.11) e Usuários (8.11/8.12);
  - os quadros do conteúdo usam o estilo novo `Panel.secao_configuracoes`.
- **As regras** (`app/rust/src/telas/configuracoes/mod.rs`, do *wip*): os menus (`Grupo`), as abas (`Aba`), quem vê cada uma (`Visivel`: sempre, a permissão de uso ou a de administração), os menus que a pessoa vê, a aba que fica quando as permissões mudam e a primeira aba de cada menu. As permissões das abas são as do web: Tema pede `cores`, Qualidade pede `config_chamadas`, Ramal SIP pede `telefonia`, Sistema pede administrar `parametros` e Usuários pede administrar `permissoes`.
- **A ligação** (`app/rust/src/telas/configuracoes/ligacao.rs`, novo):
  - o form entra na página da seção (`tabConfiguracoes`, acima do "Sair da conta") na primeira vez que ela aparece, como o histórico de chamadas, e volta na aba de antes. O fim da sessão tira o form (a próxima conta abre o dela);
  - uma `Ponte` segue as permissões de uso (2.20): os menus e as sub-abas somem sem elas, o "Administração" some sem nenhum menu dele, e a aba que perde a permissão volta ao Perfil;
  - **Servidor (1.13):** o `frmServidor` (o mesmo form e o mesmo ViewModel da primeira execução) entra no `pnlServidorEmbutido` na primeira vez que a aba aparece, sem ser refeito. Embaixo, "Dados deste computador" com o "Limpar cache" (4.6), que chama o `Nucleo::limpar_cache` fora da thread da tela e diz o resultado ("O cache foi limpo.", os arquivos em uso que saem na próxima abertura, ou a falha);
  - **Inicialização (5.7):** a chave "Iniciar com o Windows" mostra o que está no `Run` do Windows (lido a cada vez que a aba aparece, fora da thread da tela) e liga ou desliga o valor do Conversa (com o `--minimizado`). Se o Windows recusar, a chave volta e o aviso diz. As chaves do Windows chegam pelo `usar_as_chaves` (uma extensão do `Ui`): o `main` passa as de verdade e o `current_exe`; os testes, um falso. Sem elas (a instância de teste do desenvolvimento, como no `conversa://`), a chave fica desligada e o aviso diz que não foi possível conferir;
  - **Notificações e sons (2.17):** o quadro "O celular" com o aviso da regra D14, o texto do "Fazer" do FC-804;
  - **Privacidade (2.22):** o quadro "Status" com o texto do web.
- **Os handlers** (`app/rust/src/forms/configuracoes/configuracoes.rs`): os menus e as sub-abas (um handler para cada grupo de botões), a chave da Inicialização e o "Limpar cache".
- **O Ctrl+,** (DSK-12; `app/rust/src/forms/principal.rs`): abre a seção Configurações, de qualquer lugar da janela.
- **`app/rust/src/telas/principal/ligacao.rs`:** a seção Configurações embute o form; o fim da sessão o tira.
- **`app/rust/src/main.rs`:** o `usar_as_chaves_do_iniciar` passa as chaves do `HKEY_CURRENT_USER` e o executável, só no app de verdade (a instância de teste fica sem, e o valor do app instalado fica como está).
- **`app/forms/principal.json`:** a `tabConfiguracoes` sem o `estConfiguracoes` (o form entra no lugar dele; o `pnlSairDaConta` fica).
- **`app/themes/conversa-claro.json`:** os estilos `Button.menu_configuracoes`, `Button.subaba_configuracoes` e `Panel.secao_configuracoes`, só com as cores da paleta.
- **`app/locales/pt-BR.json`:** os 49 textos novos, em ordem.
- O `aylis-tool generate` refez o `app/code-sync.json` e o `app/rust/generated/` (com a classe `Switch`).

## Como foi verificado
- **`app/rust/src/telas/configuracoes/mod.rs` (3):** antes das permissões, somem só as de administração; cada aba some sem a permissão dela e o menu vazio some junto; a aba sem permissão volta ao Perfil e o menu abre a primeira aba que a pessoa vê.
- **`app/rust/tests/configuracoes.rs` (novo, 4 sem janela e as fotos):** com o banco em memória, o socket falso, um servidor falso (as permissões trocáveis) e as chaves do Windows falsas (nada vai ao registro do Windows):
  - `o_ctrl_virgula_abre_as_configuracoes_e_cada_aba_tem_o_titulo_o_texto_e_o_conteudo`: o Ctrl+, abre a seção; cada um dos 13 casos (menu e sub-aba) mostra o título, a descrição, as sub-abas e o conteúdo certos (os textos da Privacidade e do aviso D14 conferidos); a volta à seção fica na aba de antes;
  - `sem_as_permissoes_as_abas_somem_e_a_que_perde_a_permissao_volta_ao_perfil`: sem as de administração, o "Sistema", o "Pessoas" e o título "Administração" somem; sem as de uso, o Tema, a Qualidade e o Ramal SIP; a aba aberta que perde a permissão volta ao Perfil;
  - `a_inicializacao_liga_e_desliga_o_iniciar_com_o_windows_pelas_chaves`: sem as chaves, a chave desligada e o aviso; com elas, ligar grava o comando com o `--minimizado`, desligar apaga, a recusa volta a chave e mostra o aviso, e o valor de outro executável aparece ligado e não é regravado;
  - `a_aba_servidor_tem_o_assistente_o_limpar_cache_apaga_os_anexos_e_o_fim_da_sessao_tira_tudo`: o assistente entra uma vez só, o "Limpar cache" apaga o anexo baixado e o "Sair da conta" tira as Configurações;
  - `fotos_das_configuracoes` (ignorado; roda com `--ignored`): uma foto de cada aba e a janela sem as abas de administração, em `target/fotos/configuracoes-<aba>.png` (perfil, privacidade, tema, notificacoes, qualidade, dispositivos, ramal-sip, inicializacao, servidor, registro, sobre, sistema, usuarios) e `configuracoes-sem-administracao.png`.
- **Um erro achado pelo teste:** mudar o `checked` da chave pelo código também dispara o `on_change` no Aylis ("como na VCL", `Ui::set_prop`). A volta da recusa gravava de novo, sem fim, e a conferência regravava o comando de outro executável. O form guarda o que o Windows tem (`Data::iniciar`), e o handler só leva ao Windows a troca desse valor.
- **As fotos:** a primeira mostrou o cabeçalho da direita por cima do menu da esquerda (o Aylis faz o `top` antes do `left`, como a VCL). O cabeçalho, o divisor e o conteúdo passaram para um `Layout` próprio à direita (`lytLadoConfiguracoes`).
- **Provocações: 12, e 12 pegas** (cada arquivo restaurado e o hash conferido): o Ctrl+, trocado pelo Ctrl+;; a seção sem embutir as Configurações; o fim da sessão sem tirá-las; o Sistema sem a permissão de administração; o handler da chave sem conferir o valor guardado; o sucesso sem guardar o valor; a recusa sem voltar a chave; o título "Administração" sempre à mostra; a aba que fica sem a regra das permissões; o "Limpar cache" que não limpa; a aba Servidor sem o assistente; o texto da Privacidade trocado no form.
- **A bateria do bloco** (2026-11-17, com o `target` comum refeito): `cargo fmt --check`; o *clippy* com `-D warnings` (todos os alvos) e o de produção (sem `unwrap`/`expect`/`panic`) no `conversa`, sem aviso; o `cargo test -p conversa --no-fail-fast`: 458 passaram, nenhum falhou, 39 ignorados (as fotos). Os *doctests* caíram na primeira volta pelo `target` comum ("extern location … does not exist", com os outros lotes compilando) e passaram na terceira.

## Decisões
- **Um painel na seção da barra, e não uma janela:** o web abre as Configurações em modal ou na página; o desktop já tinha a seção Configurações na barra (2.1), e o Ctrl+, a abre. Uma janela à parte teria uma segunda cópia do "Sair da conta" e do avatar.
- **Os menus do web, com os do desktop no lugar do doc 07 §4:** "Inicialização", "Servidor", "Registro do app" e "Sobre" ficam entre "Chamadas e dispositivos" e "Administração". O "Acessos" do doc 07 é o "Pessoas › Usuários" do web. O "Inteligência artificial" do web (no menu Sistema) entra com a 8.17.
- **O "Em desenvolvimento" nas abas sem linha feita**, com o título e a descrição do web, como pede o lote: nada de conteúdo inventado.
- **O assistente do servidor embutido na primeira vez que a aba aparece:** ele põe o foco no endereço; embutido antes, roubaria o foco de outra aba.
- **As chaves do Windows por uma extensão do `Ui`:** o `main` passa as de verdade e os testes, as falsas, como o colar e o piscar. A instância de teste não recebe as chaves, para nunca mexer no `Run` do app instalado.
- **O estado do Windows no `Data`:** o `on_change` que o código dispara (acima) não é uma pendência do Aylis: é o comportamento da VCL, de propósito.

## Pendências / próximos passos
- **7.30:** a chave "Sugerir a continuação ao digitar" entra na Privacidade com a 7.30.
- **2.19:** a escolha do "Fechar para a bandeja" (o `fechar_para_a_bandeja` das preferências) ainda não tem lugar na tela; o web e o Kotlin não têm a opção, e o lote não a pediu.
- **2.17:** o "(opcional: escolher o tempo)" do aviso D14 não foi feito: o tempo é do servidor.
- **A opção "baixar mídia só ao clicar"** (a linha da 4.x) continua ⛔: não estava entre as que o lote pediu.
- **8.3:** o "Registro do app" (o bloco seguinte). **8.7, 8.10, 8.11, 8.13, 8.14, 8.16, 8.20:** o conteúdo das abas.

## App legado (remendos opcionais)
_(nada)_
