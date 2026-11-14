# 2026-11-14 · 09 · Etapa 4.6: os dados locais e o cache com cota

- **Fluxo:** Anexos e mídia (etapa 4)
- **Tipo:** código
- **Itens:** `TODO.md` 4.6; FC-956; DSK-31; W2 e AUT-05 (o fim da sessão); doc 07 D12 e §3.5
- **Branch:** `lote/2026-11-14-c` (lote C da rodada de 2026-11-14, saída da `iron` em `285b183`)
- **Commits:** (preencher)

## Contexto
A 4.5 (registro `2026-11-14-08`) trouxe o download dos anexos para um cache, mas sem lugar no app (o `do_sistema` deixava o cache em `None`), sem limite e sem limpeza. O doc 07 (§3.5 e D12) e o FC-956 pedem:
- o cache no `%LOCALAPPDATA%` (o perfil local), não no perfil móvel, e nada na pasta do exe;
- cota com limpeza LRU;
- o "Limpar cache" (o botão das Configurações é o FC-804, na Etapa 8);
- o fim da sessão apagando o cache da conta (W2, AUT-05). A 2.4 deixou essa parte para cá: o `Encerramento` do núcleo apaga o banco, e o cache vem depois dele.

O Kotlin apaga a pasta dos anexos no fim da sessão (`ArquivosLocais.limpar`, chamado pelo `CicloSessao`). Não tem cota, porque o Android limpa o cache do app quando precisa de espaço. No Windows ninguém limpa: a cota é do app.

## O que foi feito
- **`crates/conversa-dados/src/cache_de_anexos.rs`:**
  - **`caminho_padrao_do_cache`:** `%LOCALAPPDATA%\Conversa\cache\anexos` (fora do Windows, `$XDG_CACHE_HOME/conversa/anexos` ou `~/.cache/conversa/anexos`), no mesmo molde dos caminhos do banco, do cofre e do registro.
  - **`CacheDeAnexos::abrir_padrao`** e o **`abrir(pasta, cota)`**, com a cota em bytes e a **`COTA_PADRAO`** de 2 GiB.
  - **A cota:** ao abrir e depois de cada anexo novo, os usados há mais tempo saem até o total caber. Só contam e só saem os arquivos cujo nome é um identificador válido: o resto da pasta não é lido como anexo. O anexo que acabou de entrar não sai pela cota, nem se for maior que ela (é o que a tela vai abrir); sai no próximo.
  - **O uso:** a data de modificação do arquivo. O download a define, e o `procurar` (o anexo que sai do cache para a tela) a põe em agora, abrindo o arquivo só com a permissão de mudar os atributos (`FILE_WRITE_ATTRIBUTES`). Assim, o arquivo aberto no visualizador ou no player não impede, e o conteúdo nunca é aberto para escrita.
  - **`limpar`:** apaga os anexos e os temporários e passa o cache para a próxima **geração**. O `guardar` confere a geração de quando o download começou: o que estava no meio é apagado e não entra.
  - **O que não apagou** (um arquivo preso por outro programa) deixa a marca `limpeza-pendente`, e a próxima abertura apaga o resto antes de tudo.
  - **`ocupado`** (o total de agora, para o FC-804 mostrar) e **`cota`**.
  - **`ErroDoCache`** ganhou `SemPasta` e `Limpar`.
- **`crates/conversa-dados/src/downloads.rs`:**
  - **`DownloadsRepositorio::limpar`:** esquece as URLs guardadas e apaga o cache, em outra thread (`spawn_blocking`).
  - **A geração das URLs:** muda com a trava das URLs. A URL pedida antes de limpar e que chega depois volta para quem pediu, mas não fica guardada.
  - **O `baixar`** guarda a geração do cache antes de procurar o anexo, e o download do meio volta **`ErroDownload::Cancelado`**.
- **`crates/conversa-dados/src/nucleo.rs`:**
  - o `ConfigDoNucleo::do_sistema` abre o cache em `caminho_padrao_do_cache`; o que não abrir vai ao registro, e nenhum anexo baixa;
  - o **`Nucleo::limpar_cache`** é o "Limpar cache" no núcleo (a sessão e o banco ficam);
  - o `Encerramento` recebe o `DownloadsRepositorio`.
- **`crates/conversa-dados/src/fim.rs`:** o `Encerramento::encerrar` chama o `limpar` **depois do banco**: no 401, no vencimento do token, no "Sair da conta" e na troca de servidor, que passam todos por ele. O que não apagou vai ao registro com o aviso, e a próxima abertura termina. A documentação do módulo diz o que o fim apaga.
- **`crates/conversa-dados/src/lib.rs`:** o `pub use` do `COTA_PADRAO` e do `caminho_padrao_do_cache`.

### Os dados que já existiam
Nada precisou mudar de lugar:
- **No perfil local** (`%LOCALAPPDATA%\Conversa`) desde a etapa de cada um: o banco (`conversa.db`, 1.15), o cofre da sessão (`sessao.dat`, 1.12) e o registro (`registro\`, 1.4).
- **No perfil móvel:** as preferências (`%APPDATA%\Conversa\preferencias.json`, 1.12), que podem ir com a pessoa para outro computador do domínio (o servidor, o último login, o `dispositivo_id`).
- **O cache é novo:** até aqui, o app não tinha a pasta (a 4.5 deixou o `do_sistema` sem cache), então não há anexo baixado para levar.
- **Nada na pasta do exe:** a gravação das janelas do Aylis (`placements.json`) vai para `%LOCALAPPDATA%\<nome do exe>`, a mesma pasta `Conversa` (o Windows não diferencia maiúsculas).
- **Os apps Delphi** gravavam com outros nomes:
  - o de abril (`legado/`): `conversa.json` na pasta do exe ou no `%APPDATA%\Conversa`;
  - a nova base congelada (`delphi/`): `logs\` e `u<id>\` no `%LOCALAPPDATA%\Conversa`.

  O app novo não lê nem apaga nada disso: o "Limpar cache" só mexe em `cache\anexos`, e lá só nos nomes que são identificadores ou `.parcial`.

## Como foi verificado
- **`crates/conversa-dados/src/cache_de_anexos.rs` (5 novos, 2 ajustados):**
  - os dois da 4.5, com a cota e a geração;
  - **`a_cota_tira_os_usados_ha_mais_tempo_e_fica_com_o_que_acabou_de_entrar`:** o A, mais antigo, é aberto de novo e fica; sai o B; o arquivo que não é anexo (`leia-me.txt`, maior que a cota) não conta nem sai; o anexo maior que a cota inteira fica e tira os outros;
  - **`abrir_tira_o_que_passa_da_cota`;**
  - **`limpar_apaga_os_anexos_e_os_temporarios_e_o_download_do_meio_nao_entra`:** o da geração anterior volta `Cancelado`, sem temporário; o que começa depois entra;
  - **`a_limpeza_marcada_termina_na_proxima_abertura`;**
  - **`o_arquivo_preso_por_outro_programa_sai_na_proxima_abertura`** (só no Windows): um arquivo aberto sem o compartilhamento de apagar fica com a marca, e a abertura seguinte apaga.
- **`crates/conversa-dados/tests/downloads.rs` (7 novos, 17 no total):** com o servidor falso da API e do MinIO da 4.5:
  - **`passar_da_cota_apaga_os_usados_ha_mais_tempo`** (a linha "Teste:"): cota de 350 bytes e anexos de 100, com as datas de uso postas no teste. O A, aberto de novo do cache, fica. O D tira o B, e o B, baixado de novo pela rede, tira o C;
  - **`limpar_cache_apaga_os_anexos_e_esquece_as_urls`:** o próximo download pede outra URL;
  - **`o_download_no_meio_da_limpeza_nao_entra_no_cache`:** o MinIO segura o conteúdo 300 ms; o "Limpar cache" no meio dá `Cancelado`, sem anexo nem temporário; o download seguinte entra;
  - **`a_url_pedida_antes_da_limpeza_nao_fica_guardada`:** a API segura a URL 300 ms;
  - **`sair_da_conta_apaga_o_cache_e_as_urls`**, **`o_401_apaga_o_cache`** (o 401 do próprio `GET /anexo`) e **`o_vencimento_do_token_apaga_o_cache`** (o `exp` passa no relógio controlado).
- **`crates/conversa-dados/tests/dados_locais.rs` (novo, só no Windows):** o banco, o cofre, o registro e o cache embaixo de `%LOCALAPPDATA%\Conversa` e fora do `%APPDATA%`; as preferências em `%APPDATA%\Conversa`; nenhum caminho embaixo da pasta do exe.
- **Provocações: 15 de 15 pegas** (cada uma desfeita, conferida com o hash e testada de novo; nenhuma falhou por compilação):
  1. a cota tirando os usados há menos tempo (a ordem ao contrário): `passar_da_cota_apaga_os_usados_ha_mais_tempo`;
  2. a cota mil vezes maior (nunca aplicada): o mesmo;
  3. o anexo que acabou de entrar sem a proteção: `a_cota_tira_os_usados_ha_mais_tempo_e_fica_com_o_que_acabou_de_entrar`;
  4. o anexo aberto do cache sem marcar o uso: `passar_da_cota_…` (saía o A, aberto de novo, no lugar do B);
  5. o `limpar` sem mudar a geração: `o_download_no_meio_da_limpeza_nao_entra_no_cache`;
  6. o `guardar` sem conferir a geração: `limpar_apaga_os_anexos_e_os_temporarios_e_o_download_do_meio_nao_entra`;
  7. a abertura sem olhar a marca: `a_limpeza_marcada_termina_na_proxima_abertura` e `o_arquivo_preso_por_outro_programa_sai_na_proxima_abertura`;
  8. a marca gravada com outro nome: `o_arquivo_preso_…`;
  9. a abertura sem aplicar a cota: `abrir_tira_o_que_passa_da_cota`;
  10. o cache em `%LOCALAPPDATA%\Conversa\anexos` (fora da pasta `cache`): `os_dados_ficam_no_perfil_local_…`;
  11. o `limpar` sem esquecer as URLs: `limpar_cache_apaga_os_anexos_e_esquece_as_urls` e `sair_da_conta_apaga_o_cache_e_as_urls`;
  12. a URL pedida antes de limpar guardada depois: `a_url_pedida_antes_da_limpeza_nao_fica_guardada`;
  13. o download do meio voltando `Corrompido` no lugar de `Cancelado`: `o_download_no_meio_…`;
  14. o `Encerramento` sem limpar o cache: `sair_da_conta_…`, `o_401_apaga_o_cache` e `o_vencimento_do_token_apaga_o_cache`;
  15. o `Nucleo::limpar_cache` sem limpar: os três testes do "Limpar cache".
  - **Sem provocação:** o `do_sistema` abrindo o cache (ver "Decisões").
- `cargo fmt`; `cargo clippy -p conversa-dados --all-targets -- -D warnings` e a regra de produção (sem `unwrap`/`expect`/`panic`/`todo`/`unimplemented`): limpos. `cargo test -p conversa-modelo -p conversa-rede -p conversa-dados`: tudo passou (o `fim_da_sessao.rs` da 2.4 inclusive). `cargo check -p conversa` (o app): compila. A verificação completa (`ferramentas/verificar.ps1`) é do agente que junta os lotes.
- **O `target` dividido com os outros lotes** (registro `2026-11-14-08`): antes de cada rodada, a data dos fontes deste lote foi atualizada, e as falhas das provocações foram lidas uma a uma (nenhuma foi erro de compilação).
- **Sem tela neste bloco:** nenhuma foto.

## Decisões
- **O LRU pela data de modificação, sem índice:**
  - **A data de acesso do NTFS não serve:** o Windows costuma não atualizá-la (`NtfsDisableLastAccessUpdate`) e, quando atualiza, é com até 1 h de atraso.
  - **Um índice à parte** (um arquivo, ou uma tabela no banco, que pediria mexer no esquema) pode ficar diferente da pasta: o app fechado no meio, o arquivo apagado à mão, o antivírus. Também pediria uma gravação a mais a cada uso.
  - **A data de modificação está livre:** o conteúdo de um identificador nunca muda, a data é gravada junto com o arquivo e o renomear a mantém.
  - **A ordem** é da mais antiga para a mais nova, e o nome desempata, para a ordem não depender da listagem da pasta.
  - **A data é lida pelo arquivo** (`fs::metadata`), não pela listagem da pasta (`DirEntry::metadata`), que no NTFS pode estar atrasada.
- **A cota de 2 GiB:** cabem dois anexos do tamanho máximo (1 GiB) ou milhares de fotos, e é pouco num disco de hoje. A cota fica no `abrir`, e o FC-804 pode torná-la configurável.
- **O anexo que acabou de entrar não sai pela cota:** sem isso, um vídeo maior que a cota seria baixado e apagado na mesma hora, e a tela não teria o que abrir.
- **A geração em vez de esperar os downloads:** o "Limpar cache" e o fim da sessão não esperam a rede; o download do meio termina e é jogado fora. A geração é conferida com a mesma trava do renomear, então nenhum anexo entra depois da limpeza.
- **O "Limpar cache" também esquece as URLs:** elas não têm o token, mas dão o anexo a qualquer um (S4). Depois do fim da sessão, não sobra nada da conta na memória.
- **A marca da limpeza:** no Windows, o arquivo aberto por outro programa sem o compartilhamento de apagar não sai. Em vez de deixar o anexo da conta anterior no disco para sempre, a próxima abertura do app apaga o resto, antes da sessão nova.
- **Só o que é do cache sai:** o `limpar` e a cota mexem só nos nomes que são identificadores, nos `.parcial` e na marca. Um arquivo posto à mão na pasta não é apagado.
- **O `do_sistema` sem teste:** ele abre as pastas de verdade do usuário (as preferências, o cofre com a DPAPI, o banco), como na 1.12 e na 1.15. O lugar do cache é conferido pelo `caminho_padrao_do_cache` (`tests/dados_locais.rs`), e a ligação, pela leitura do código.

## Pendências / próximos passos
- **"O app instalado não escreve em `Program Files`"**: fica ⛔ na linha do `TODO.md`. O instalador é o FC-909 (Etapa 9), e o teste é com o app instalado. Pelo código, nenhum caminho sai da pasta do exe (`tests/dados_locais.rs`).
- **O botão "Limpar cache" nas Configurações** (FC-804, Etapa 8) chama o `Nucleo::limpar_cache` e pode mostrar o `ocupado`.
- **O "Baixar"** (4.10) copia do cache para `Downloads\Conversa`, e a cópia não entra na cota nem na limpeza.
