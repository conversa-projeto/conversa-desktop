# 2026-11-26 · 39 · Etapa 9.2: o instalador por usuário no `.aylisproj`

- **Fluxo:** Extras e distribuição (etapa 9)
- **Tipo:** configuração | build | documentação
- **Itens:** TODO 9.2 (FC-909, DSK-18; doc 07 D19; doc 04 §3.7), 4.6 (FC-956), 5.7, 5.8, 1.17; IR-23 (atualizada), IR-132, IR-133, IR-134 (novas); rodada 8, lote C
- **Branch:** `lote/2026-11-26-r8-c` (saída da `iron` em `3b9428c`)
- **Commits:** (preencher)

## Contexto
A 9.2 pede o `aylis-tool publish --installer` por usuário, sem administrador, com o atalho do AUMID, o `conversa://`, o iniciar com o Windows ligado por padrão, a desinstalação limpa e os avisos de terceiros. Combinado para esta rodada: não instalar nada na máquina nem rodar o instalador; conferir o que o Aylis gera e configurar o que der; o que faltar vira IR.

## O que o `aylis-tool publish --installer` da 0.12.0 faz (lido na `aylis-conversa`, só leitura)
- O tipo vem do `publish.windows.installer` (`aylis-project` `WindowsOptions`): `msi` (o padrão: WiX, **por máquina**, em Arquivos de Programas), `nsis` ou `inno` (os dois `.exe` **por usuário**: `RequestExecutionLevel user` / `PrivilegesRequired=lowest`, em `%LOCALAPPDATA%\Programs\<app>` por padrão; `aylis-tools` `win_installer.rs`).
- NSIS e Inno: o atalho no Menu Iniciar (**sem AppUserModelID**), a desinstalação em Aplicativos (no `HKCU`), os dados de versão no instalador, o 64 bits obrigatório; e, pelo projeto, o "Iniciar com o Windows" (`autostart` `on`/`off`, com o `autostart_args`; o valor `Run\<app>` = `"<exe>" <args>`, mantido como o usuário deixou ao atualizar), o atalho na área de trabalho, fechar o app aberto (`close_running`), abrir no fim (`run_after_install`), os arquivos ao lado do executável (`files`) e a pergunta de apagar **uma** pasta de dados ao desinstalar (`data_dir`).
- O protocolo: só os prefixos dos `UrlScheme` ligados nos forms (`publish.rs` `url_schemes`).
- A assinatura (o `codesign.rs`): o `.exe` e o instalador, com o certificado da máquina (Opções da IDE), se houver; sem ele, só um aviso.
- O `makensis` vem das ferramentas da IDE, do `NSIS_HOME`, de `Program Files\NSIS` ou do `PATH`; o `ISCC` do Inno, das ferramentas, de `Inno Setup 6` ou do `PATH`; o WiX, do pacote do "Verificar ambiente". **Nenhum dos três está nesta máquina**: o pacote não foi gerado (o `publish` para no "NSIS não encontrado"). Baixar o NSIS fica para o responsável autorizar.

## O que foi feito
- **`app/Conversa.aylisproj`**, o `publish.windows` novo:
  - `"installer": "nsis"`: por usuário, sem administrador, em `%LOCALAPPDATA%\Programs\Conversa` (nada em `Program Files`: a 4.6);
  - `"files": ["avisos/AVISOS-DE-TERCEIROS.txt"]`: os avisos de terceiros (registro `-38`) ao lado do `Conversa.exe`, e o desinstalador o apaga;
  - `"autostart": "on"`, `"autostart_args": "--minimizado"`: a caixa "Iniciar com o Windows" marcada, o mesmo valor que a aba Inicialização grava (5.7: `Run\Conversa` = `"<exe>" --minimizado`), e a desinstalação o tira;
  - `"close_running": true` (o app aberto segura o `.exe`: o instalador e o desinstalador perguntam e fecham), `"run_after_install": true`;
  - `"data_dir": "{localappdata}/Conversa"`: a desinstalação pergunta se apaga também os dados (o banco, o cofre da sessão, o registro, o cache); sem o "sim", ficam (a 9.2: os dados do usuário só se ele pedir).
- **Doc 09:** a IR-23 com o que a 0.12.0 já faz (a assinatura); as IRs novas:
  - **IR-132** (P2): o atalho sem o `System.AppUserModel.ID` (NSIS, Inno e `.msi`);
  - **IR-133** (P2): o protocolo só pelo `UrlScheme` (o Conversa trata o `conversa://` pelo `conversa-sistema`) e a desinstalação que não tira as chaves que o app grava no `HKCU` (`Software\Classes\conversa`, `Software\Classes\AppUserModelId\Conversa.Desktop`);
  - **IR-134** (P3): o `data_dir` de uma pasta só (o Conversa usa o `%LOCALAPPDATA%\Conversa` e o `%APPDATA%\Conversa`);
  - a **IR-135** (P3, a versão em dois lugares) é da 9.3 (registro `-37`).
- **`TODO.md`:** a 9.2, a 9.3 e a 9.5 marcadas (abaixo); a 4.6 com a nota do teste "não escreve em Program Files".

## O binário da libwebrtc (lote A)
- O lote A desta rodada traz o `webrtc-sys` da LiveKit, que baixa o binário pré-compilado no build e, pelo que se sabe do crate (não conferido nesta rodada: o código do lote A não foi lido), o **liga estaticamente** no executável (o `webrtc.lib`): sem DLL para pôr no `publish.windows.files`. O lugar que fica pronto é o dos avisos: a entrada da libwebrtc no `app/avisos/outros.json`, que só entra com o `webrtc-sys` no grafo, com o `LICENSE.md` inteiro do binário (registro `-38`). Na junção do lote A, conferir que o `webrtc-sys` liga mesmo estático (se trouxer DLL, ela entra no `files`) e rodar o `cargo run -p avisos-de-terceiros`.

## Como foi verificado
- O `aylis-tool generate app/Conversa.aylisproj` lê o projeto com o `publish.windows` novo (o mesmo `aylis-project` do `publish`).
- O roteiro NSIS que sairia foi conferido pelo código do `nsis_script` com estas opções: `RequestExecutionLevel user`; `InstallDir "$LOCALAPPDATA\Programs\Conversa"`; o `File` do `AVISOS-DE-TERCEIROS.txt` e o `Delete` dele no desinstalador; a seção "Iniciar com o Windows" marcada com `'"…\Conversa.exe" --minimizado'`; o `AylisCloseApp` na instalação e na desinstalação; o `MessageBox` do "Apagar também as configurações e os dados?" com o `RMDir /r "$LOCALAPPDATA\Conversa"`.
- O pacote não foi gerado (falta o NSIS) e nada foi instalado.

## Decisões
- NSIS, e não Inno: os dois são por usuário e o Aylis faz o mesmo com os dois; o NSIS mantém as escolhas ao atualizar pelo próprio roteiro (`AylisKeepChoices`, com teste no Aylis) e é um instalador só (o `makensis`), sem o Pascal do `[Code]` do Inno. O `.msi` é por máquina (fora da D19).
- O `conversa://` continua registrado pelo app na primeira abertura (5.8) até a IR-133; nada de `UrlScheme` no form (seria um segundo dono do link, com a instância única dele).

## Pendências / próximos passos
- **Baixar o NSIS** (pedido ao responsável no relatório da rodada: o `nsis-3.x-setup.exe` de nsis.sourceforge.io, por volta de 1,5 MB; o tamanho exato a conferir antes) ou apontar o `NSIS_HOME`; então `aylis-tool publish app/Conversa.aylisproj --installer` e conferir o conteúdo do `.exe` (o 7-Zip abre).
- ⚠️ 👤 O teste numa conta sem administrador (instalar, abrir pelo Menu Iniciar, toast com o nome certo, desinstalar sem sobras) e o "não escreve em `Program Files`" (4.6): do responsável.
- IR-132, IR-133, IR-134 no Aylis.
