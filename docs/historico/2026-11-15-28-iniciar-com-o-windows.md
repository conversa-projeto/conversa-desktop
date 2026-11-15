# 2026-11-15 · 28 · Etapa 5.7: iniciar com o Windows, na bandeja

- **Fluxo:** Notificações e integração com o Windows (etapa 5); cita o fluxo "Aylis (antes Iron)" (o contorno da IR-21 em uso, doc 09, sem mudança no Aylis)
- **Tipo:** código
- **Itens:** `TODO.md` 5.7 (e a nota na 5.1); FC-615; DSK-08; IR-21 (o contorno)
- **Branch:** `lote/2026-11-15-r4-b`
- **Commits:** `8612946` (o código, o registro, o índice e o doc 09); o seguinte marca o `TODO.md` e preenche este campo

## Contexto
O DSK-08 pede o Conversa abrindo com o Windows, direto na bandeja, sem janela (o app de mensagens que fica de fundo). O web não tem (é uma aba), e o Kotlin também não (o Android sobe o serviço sozinho). O Aylis só oferece o "iniciar com o Windows" na **instalação** (o `autostart` do `publish`); ligar e desligar com o app aberto é a IR-21, e o contorno do doc 09 §2 é o valor no `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, gravado pelo app.

Antes deste bloco, o app só olhava os argumentos na segunda instância (para repassar à primeira, 1.17); a primeira os ignorava, e o `abrir_de_novo` sempre trazia a janela.

## O que foi feito
- **`crates/conversa-sistema/src/chaves_do_usuario.rs` (novo):** o *trait* `ChavesDoUsuario` (`ler`, `gravar`, `apagar_valor`; só texto, só no `HKEY_CURRENT_USER`, o caminho relativo a ele, o nome vazio é o "(Padrão)") e o `ErroDasChaves`. O `do_sistema()` dá as de verdade (`RegGetValueW`, `RegSetKeyValueW`, `RegDeleteKeyValueW`; o que não existe volta `None` e apagar o que não existe não é erro); fora do Windows, `None`. Nos testes do crate, o falso `ChavesNaMemoria` (um mapa, sem caixa como o registro, e a recusa sob pedido).
- **`crates/conversa-sistema/src/iniciar_com_o_windows.rs` (novo):**
  - `CHAVE_DO_INICIAR` (o `Run` do usuário), `NOME_NO_INICIAR` (`Conversa`) e o `ARGUMENTO_MINIMIZADO` (`--minimizado`);
  - `comando(exe)`: `"<exe>" --minimizado`, com o caminho **entre aspas** (o `C:\Program Files\…` tem espaço); o caminho vazio, relativo ou com aspas não serve;
  - `definir(chaves, exe, ligar)`: ligar grava (o valor de outro caminho é trocado), desligar apaga;
  - `situacao(chaves, exe)`: `Desligado`, `Ligado` ou `LigadoComOutroComando` (outro caminho, ou sem o `--minimizado`), sem diferenciar maiúsculas no caminho.
- **`crates/conversa-sistema/src/argumentos.rs` (novo):** o `ArgumentosDoApp::ler`: o `--minimizado` exato liga o `minimizado`; o resto só se conta (vem de fora: nada dele vai ao registro do app).
- **`crates/conversa-sistema/src/lib.rs`:** os três `pub mod` no fim e as linhas na lista. **`Cargo.toml`:** a *feature* `Win32_System_Registry` do `windows`, comentada.
- **`app/rust/src/telas/principal/inicio.rs` (novo):**
  - `usar_os_argumentos(ui, argumentos)`: com o `--minimizado`, o form principal abre com a janela escondida (o `Ui::set_start_hidden` do Aylis, que a plataforma pergunta ao criar a janela) e o núcleo fica com a janela escondida (`definir_janela_visivel(false)`: a presença inativa e a lista sem a recarga de 2 em 2 min, como na bandeja da 2.19). Sem o aviso da primeira vez na bandeja (quem pediu foi a pessoa, no iniciar);
  - `trazer_a_janela(argumentos)`: o pedido de outra instância com o `--minimizado` não traz a janela.
- **`app/rust/src/telas/principal/ligacao.rs`:** o `abrir_de_novo` lê os argumentos e, com o `--minimizado`, deixa a janela onde está. **`mod.rs`:** o `pub mod inicio`.
- **`app/rust/src/main.rs`:** o `argumentos_do_processo()` (o mesmo do repasse) e, antes do `run`, o `usar_os_argumentos`.

## Como foi verificado
- **`crates/conversa-sistema` (7 novos, sem escrever no registro):**
  - *o valor gravado tem o caminho entre aspas e o `--minimizado`:* só o valor `Conversa`, na chave `Run` do usuário, com `"C:\Program Files\Conversa\conversa.exe" --minimizado`;
  - *ligar e desligar:* desligado no começo; ligar liga, ligar de novo não duplica; desligar apaga o valor, e desligar de novo não é erro;
  - *outro caminho conta como ligado, e ligar o acerta:* o de outra pasta e o sem o argumento são `LigadoComOutroComando`; ligar os troca; o caminho em minúsculas é o mesmo;
  - *o caminho que não serve não vai ao registro:* o vazio, o relativo e o com aspas;
  - *a recusa do registro volta como erro*, no ligar e no desligar;
  - *o `--minimizado` só com o argumento exato* (`argumentos.rs`);
  - *ler o que não existe é nada:* o `ChavesDoWindows` **só lê** um valor e uma chave que não existem (nenhum teste escreve no registro).
- **`app/rust/tests/iniciar_com_o_windows.rs` (novo, 3, sem janela):**
  - *com o `--minimizado`, a janela nasce escondida na bandeja e o clique a traz:* com o núcleo na conta (o servidor e o socket falsos), o form abre como o `run` do Aylis abre, o `take_start_hidden` diz escondida, nenhum `Show`, a janela escondida no núcleo, nenhum aviso; o clique no ícone pede o `Show` e a janela volta à mostra;
  - *sem o `--minimizado`, a janela abre como sempre* (nem com `--MINIMIZADO`, `minimizado` ou outro argumento);
  - *outra instância com o `--minimizado` deixa a janela onde está*, e o pedido sem argumentos a traz.
- Os vizinhos: `bandeja` (3) e `base_da_janela` (7, com o `abrir_de_novo`) continuam verdes.
- **A bateria:** `cargo fmt`, os dois `clippy` (`--all-targets -D warnings` e o de produção sem `unwrap`/`expect`/`panic`) do `conversa-sistema` e do `conversa`, e os testes: verdes.
- **Provocações: 13 de 13 pegas** (`provocar-lote.ps1`, cada uma desfeita e conferida): o caminho sem aspas; a recusa do caminho com aspas e a do relativo tiradas; o desligar que não apaga; o caminho comparado com a caixa; o valor ausente como ligado; o `ligado()` só com o mesmo comando; o `--minimizado` por pedaço do texto; o "não existe" do `RegGetValueW` tratado como erro; sem o `set_start_hidden`; sem o `definir_janela_visivel(false)`; o `trazer_a_janela` sempre verdadeiro; o `abrir_de_novo` sem a pergunta.
- **Sem foto:** nada muda no desenho da janela (a janela só nasce escondida).
- 👤 **O Teste da linha** (reiniciar o Windows com a opção ligada deixa o app na bandeja, sem janela) é do responsável: reinicia o computador, e a opção nas Configurações é da Etapa 8.

## Decisões
- **O valor `Conversa`** (o nome que a pessoa vê no Gerenciador de Tarefas › Inicializar), com o caminho entre aspas e o argumento fora delas, como o Windows espera.
- **Ligado com outro comando conta como ligado:** a tela das Configurações (FC-804) mostra a opção ligada, e ligar de novo acerta o caminho (a instalação que mudou de pasta). O app não reescreve sozinho o valor ao abrir: quem muda é a pessoa (Etapa 8) ou o instalador (Etapa 9).
- **O `--minimizado` repassado por outra instância não traz a janela:** é o iniciar com o Windows de novo (por exemplo, com o app aberto à mão antes do `Run`).
- **O falso das chaves fica no teste do `conversa-sistema`:** a lógica do valor é toda dele, e o app ainda não liga nem desliga (a tela é a da Etapa 8). Quando a tela vier, um falso no `conversa-testes` serve aos testes dela.

## Pendências / próximos passos
- **5.7 ⛔ a opção nas Configurações › Inicialização** (FC-804, Etapa 8: liga e desliga pelo `iniciar_com_o_windows::definir`); o padrão ligado no instalador (FC-909, Etapa 9).
- **5.7 Teste 👤:** reiniciar o Windows com a opção ligada.
- **IR-21:** com o `set_autostart` no Aylis, o app troca o `conversa-sistema` por ele.
- **Para quem junta as branches:** o `conversa-sistema` ganhou três `pub mod` no fim do `lib.rs` (o lote A também mexe nele) e a *feature* do registro no `Cargo.toml`; o `main.rs` ganhou o `argumentos_do_processo` e o `usar_os_argumentos` antes do `ao_receber` da instância; o `principal/ligacao.rs` mudou o `abrir_de_novo`; o `principal/mod.rs` ganhou o `pub mod inicio`.
