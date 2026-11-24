# 2026-11-24 · 87 · Sistema e Acessos nas Configurações

- **Fluxo:** Nova base Rust + Aylis
- **Tipo:** código
- **Itens:** TODO 8.11, 8.12 e 8.17; FC-808, FC-813, FC-812; CFG-07, CFG-08, AUT-09; FC-816 (do Android)
- **Branch:** `rajada/2026-11-24-1-w17` (rajada 1, agente w17)
- **Commits:** `6c3b6f8` (8.11 e 8.12)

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
- no teste da tela: o número de linhas do bot aberto (8, com o grupo "Outras" do `enviar_mensagem`) e a ordem das linhas.

## Decisões
- A lista de Acessos é uma `VirtualList` só, "achatada": a pessoa aberta ganha embaixo as linhas de grupo e de pares de caixas. Assim cabem os códigos que o servidor criar depois (grupo "Outras") sem mexer no form.
- Só uma pessoa aberta por vez (como o web).
- Os segredos (chave do Firebase e tokens) só vão quando a pessoa digita algo ou pede para remover; o campo é limpo a cada leitura e nunca recebe o valor salvo.

## Pendências / próximos passos
- 👤 8.11 e 8.12: os testes com a conta administradora de teste e o `psql` ficam com o responsável.
