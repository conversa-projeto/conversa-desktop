# 2026-11-24 · 87 · Sistema e Acessos nas Configurações

- **Fluxo:** Nova base Rust + Aylis
- **Tipo:** código
- **Itens:** TODO 8.11, 8.12 e 8.17; FC-808, FC-813, FC-812; CFG-07, CFG-08, AUT-09; FC-816 (do Android)
- **Branch:** `rajada/2026-11-24-1-w17` (rajada 1, agente w17)
- **Commits:** `6c3b6f8` (8.11 e 8.12), `5115556` (8.17)

## Contexto
As abas Administração › Sistema e Pessoas › Usuários das Configurações existiam desde a 8.2 só com o "Em desenvolvimento". Este registro traz as duas telas do web (`ConfiguracaoSistema.vue`, `ConfiguracaoAcessos.vue`, `utils/permissoesUso.ts`) e, na 8.17, a parte de inteligência artificial do Sistema. Rajada sem build: nada foi compilado aqui (o agente do build da rajada 1 compila e roda os testes).

## O que foi feito
- **Modelo** (`crates/conversa-modelo`):
  - `acessos.rs`: as permissões do sistema, as pessoas (espaço, "Usuário desde", bot), os grupos do web (Administração, Enviar, Mensagens, Grupos, Chamadas, Configurações e "Outras" para os códigos novos), os nomes curtos do `NOMES_PERMISSAO`, o modo aberto (ninguém com `permissoes`), a lista "achatada" que se abre (`linhas`) e a regra das próprias travadas (`propria_marcada`); 6 testes;
  - `parametros.rs`: os parâmetros do sistema, o que mudou na tela (`alteracao`, só os campos mexidos), os segredos (`MudancaDoToken`: manter, trocar ou remover; o `Segredo` não aparece no `Debug`), os dias de gravação (0 a 36 500); 4 testes.
- **Rede** (`crates/conversa-rede/src/api.rs`, seção "Sistema"): `GET/PATCH /parametros`, `GET /permissoes`, `PUT /permissao/usuario` e `DELETE /permissao/usuario?usuario_id=&codigo=` (os DTOs já estavam em `dto/sistema.rs`).
- **Dados** (`crates/conversa-dados`): `AdministracaoRepositorio` (`administracao.rs`): lê e salva os parâmetros (salvo, relê os recursos, por causa da IA e da transcrição), lê os acessos e concede/retira (relê as minhas permissões depois); `PermissoesRepositorio::recarregar` e `RecursosRepositorio::recarregar`; teste `tests/administracao.rs` com o servidor falso (5).
- **Telas** (`app/`):
  - forms novos `frmSistema` (`forms/configuracoes/sistema.json`) e `frmAcessos` (`forms/configuracoes/acessos.json`), embutidos nos painéis novos `pnlSistemaEmbutido` (em `lytAbaSistema`) e `pnlAcessosEmbutido` (em `lytAbaUsuarios`) do `configuracoes.json`, logo depois do `lytAbaPerfil`;
  - `telas/configuracoes/sistema/` e `telas/configuracoes/acessos/` (ViewModel + ligação) e os handlers em `rust/src/forms/configuracoes/{sistema,acessos}.rs`; as duas telas são lidas de novo a cada vez que a aba aparece e saem ao trocar de aba ou de seção (como o Perfil);
  - Sistema: Cadastro, Firebase (a chave privada nunca volta: só "(configurada)"/"(não configurada)"), Chamadas (relay, dias de gravação), Transcrição e o bucket (só leitura); "Salvar" só com mudança, "Salvando...", "Configurações salvas." e o erro do servidor;
  - Usuários: busca, aviso do modo aberto, a lista que se abre por pessoa (clique, Espaço ou Enter), o total "N de M", "Usuário desde", o espaço, os selos Administração e Bot, as caixas por grupo; as próprias marcadas travadas com a dica "Você não pode retirar as próprias permissões"; a caixa trava enquanto o pedido vai;
  - cor nova da paleta `aviso_soft` (`ausente/12` e `ausente/16`) para o aviso do modo aberto; textos novos no `pt-BR.json` (os do web);
  - teste sem janela `app/rust/tests/sistema_e_acessos.rs` (3 e o das fotos, ignorado).
- **Sistema › Inteligência artificial (8.17)**:
  - a sub-aba nova `btnAbaIa` ("Inteligência artificial", depois do `btnAbaSistema`) e a `Aba::Ia` no menu Sistema, com a permissão `parametros`; ela usa o mesmo lugar (`lytAbaSistema`/`pnlSistemaEmbutido`) e o mesmo `frmSistema`, com a parte `ParteDoSistema::Ia` (o `lytParteIa` novo no form): trocar entre as duas abas refaz o form e lê de novo, como os dois componentes do web;
  - endereço, modelo e token da IA; o servidor de embeddings (endereço, token só com o endereço próprio, modelo); os tokens em campos de senha, nunca preenchidos: só "(configurado)"/"(será removido)"/"(sem token)" e "Remover o token"/"Manter o token"; "O token salvo nunca é mostrado.";
  - "Testar conexão" e "Testar embeddings" com o que está na tela, antes de salvar (`POST /parametros/ia/testar` e `/parametros/ia/testar-embeddings`, DTOs novos em `dto/sistema.rs`; `AdministracaoRepositorio::testar_ia`/`testar_embeddings`; as regras em `conversa_modelo::parametros::{teste_da_ia, teste_dos_embeddings}`): o token digitado só vai no corpo; com o endereço próprio dos embeddings, o token deles, senão o da IA (o web); "Funcionando (1,2 s): …" ou o erro;
  - testes: 1 de modelo, 1 do repositório e 1 sem janela (`a_inteligencia_artificial_testa_e_salva_o_token_sem_mostrar`).

## Como foi verificado
- Rajada sem build: **nada compilado nem rodado aqui**. Os JSON validados com o `node`; os `.rs` passados no `rustfmt`.
- Provocações: não feitas (rajada sem build).

## Para o agente do build
APIs usadas sem certeza (conferir na compilação e nos testes):
- o `placeholder` do `Memo` (`memChaveFcm`); se não existir, tirar do JSON e o texto do catálogo;
- o ícone `chevron-down`/`chevron-right` no `Icon` da linha da pessoa;
- a cor `aviso_soft` com o alfa (`ausente/12`) na paleta;
- o `on_click` da `CheckBox` (usado para separar o clique da pessoa do `set_checked` do código);
- `VirtualList::set_sizes(ui, "52;28")` com as alturas por linha, e `VirtualList::item`/`ui.find_in` para os componentes da linha;
- o `Label` com `auto_size` à esquerda e o `markup` do `lblNomeAcessos` e do `lblBucketSistema` (o nome passa por `escapar`);
- no teste da tela: o número de linhas do bot aberto (8, com o grupo "Outras" do `enviar_mensagem`) e a ordem das linhas;
- 8.17: o `set_text` do código num `Edit` disparar o `on_change` (o teste da IA digita o token assim e espera o "Salvar" ligar); os botões `flat` do "Remover o token"; o `ui.free` e o `create_in` na mesma chamada do `mostrar_em` ao trocar de parte; o `password` nos dois `Edit` dos tokens (sem o `sensitive`, que nenhum form usa ainda).

## Decisões
- A lista de Acessos é uma `VirtualList` só, "achatada": a pessoa aberta ganha embaixo as linhas de grupo e de pares de caixas. Assim cabem os códigos que o servidor criar depois (grupo "Outras") sem mexer no form.
- Só uma pessoa aberta por vez (como o web).
- Os segredos (chave do Firebase e tokens) só vão quando a pessoa digita algo ou pede para remover; o campo é limpo a cada leitura e nunca recebe o valor salvo.

## Pendências / próximos passos
- 👤 8.11 e 8.12: os testes com a conta administradora de teste e o `psql` ficam com o responsável.
- 👤 8.17: salvar e testar contra um servidor de IA de verdade, com a conta administradora de teste (o token nunca volta na tela nem no registro: conferir o registro do app depois).
- Números reservados e não usados: IR-118, IR-119 e S82 (nada faltou no Aylis nem no servidor).
