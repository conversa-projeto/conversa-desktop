# 2026-11-14 · 03 · Etapa 4.12: os recursos do servidor

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.12; FC-419; GER-08; S10
- **Branch:** `lote/2026-11-14-a`
- **Commits:** (preencher)

## Contexto
O servidor diz o que tem configurado no `GET /recursos` (doc 01 §13.3): `{transcricao, ia, conhecimento}`. O web lê uma vez por janela (`useRecursos`). O Kotlin lê a cada sessão e tenta de novo a cada 30 s até conseguir (`RecursosRepositorio`). A S10 pede também a leitura a cada reconexão: o administrador pode ligar ou desligar a IA ou o transcritor com o app aberto.

As sugestões de pasta (3.23) esperavam este item: elas só aparecem com a IA ligada. O "Transcrever" (4.13) e o resumo da conversa (Etapa 7) vão usar o mesmo repositório.

O `ConversaApi::recursos` já existia (registro `2026-11-09-25`), assim como o `RecursosDto`.

## O que foi feito
- **`crates/conversa-modelo/src/sistema.rs`:** o `Recursos` (`transcricao`, `ia`, `conhecimento`), o modelo do Kotlin.
- **`crates/conversa-dados/src/recursos.rs` (novo):** o `RecursosRepositorio`.
  - Os recursos ficam num `Estado<Option<Recursos>>`. `None` quer dizer ainda não se sabe (e sem sessão). O `ia_ligada()` só é verdadeiro com a IA lida como ligada.
  - **Quando lê:** no começo de cada sessão e a cada reconexão do socket. A primeira conexão da sessão não lê de novo: a leitura do começo já cobre.
  - **Sem resposta:** fica o que já se sabia, e tenta de novo depois da pausa (30 s, a do Kotlin) até conseguir.
  - **A sessão que muda** larga a leitura e as tentativas. O fim da sessão esquece: outra conta não herda.
  - A leitura vai ao registro só com os três valores.
- **`crates/conversa-dados/src/nucleo.rs`:**
  - `ConfigDoNucleo::recursos` (`ConfigDosRecursos`: ler ou não, e a pausa). O padrão não lê, como o `ler_as_permissoes`, e o `do_sistema` (o app) liga;
  - a tarefa nasce com o núcleo, com o usuário da sessão e o estado do socket;
  - `Nucleo::recursos()`.
- **`crates/conversa-dados/src/lib.rs`:** o módulo e o `ConfigDosRecursos`/`RecursosRepositorio` públicos.

## Como foi verificado
- **`crates/conversa-dados/tests/recursos.rs` (novo, 3)**, com o servidor falso e o socket falso:
  - `os_recursos_chegam_a_cada_sessao_e_o_fim_da_sessao_esquece`:
    - sem sessão, desconhecidos e nada pedido;
    - a sessão lê uma vez, com o token dela, e a primeira conexão do socket não lê de novo;
    - o fim esquece, e a conta seguinte lê os dela.
  - `cada_reconexao_le_de_novo_e_sem_resposta_fica_o_que_se_sabia_ate_conseguir`:
    - a IA ligada no servidor chega na reconexão;
    - fora do ar, fica o que já se sabia, e as tentativas respeitam a pausa;
    - a tentativa que deu certo para as outras.
  - `a_sessao_que_muda_larga_a_tentativa_e_desligado_nada_e_pedido`:
    - a conta que sai para de tentar;
    - a seguinte lê com o token dela;
    - desligado, nada é pedido, nem com sessão e socket.
- Provocações: **10 de 10** pegas, cada uma com o arquivo restaurado e o hash conferido:
  - a leitura ligada trocada pela desligada;
  - a primeira conexão lendo de novo; a reconexão sem ler; a conexão da sessão nova contada como reconexão;
  - o fim da sessão sem esquecer;
  - sem a pausa entre as tentativas; sem tentar de novo;
  - a IA lida do transcritor; o `ia_ligada` contando o transcritor; o conhecimento sempre desligado.
- `cargo test -p conversa-dados`, `-p conversa-modelo`, `-p conversa`; os dois *clippy*; `cargo fmt --check`. Cada comando do cargo com os fontes tocados antes (o `target` é comum aos lotes).

## Decisões
- **A reconexão lê de novo, além da sessão** (S10). O Kotlin só lê por sessão. O desktop fica aberto por dias, e o administrador pode mudar a IA nesse tempo.
- **`None` até saber:** a tela de cada função decide. As funções de IA ficam escondidas até a IA ser lida como ligada (o `recursos.ia` do web começa falso). O "Transcrever" fica como estava até saber, como no Kotlin, e o 400 do servidor continua desligando.
- **Desligado por padrão no `ConfigDoNucleo`**, como as permissões: os testes que não são dos recursos não recebem um `GET /recursos` a mais.

## Pendências / próximos passos
- **Teste da 4.12** (⛔ depende da 4.13): sem transcritor no servidor de desenvolvimento, "Transcrever" some e o já transcrito continua aparecendo.
- O uso pelas telas: as sugestões de pasta (3.23, o registro seguinte), o "Transcrever" (4.13) e o resumo (Etapa 7).
