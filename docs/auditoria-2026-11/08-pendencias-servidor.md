# 08 — Pendências no servidor (`conversa`) que afetam o cliente desktop (Rust + Iron)

**Data:** 2026-11-08 · **Servidor lido:** `conversa` em `331083b` (2026-10-22, "Presença: a aba parada, mas visível, continua com a conversa aberta") · **Web lido:** `conversa-web` em `1dab7dd` (2026-10-27) · **Fontes:**
- `conversa-desktop/docs/auditoria-2026-10/08-pendencias-servidor.md` (FMX/Windows, 2026-10-08/09, servidor `779c8ed`): S1–S16 vistas do desktop, S17–S24 novas e W1–W4;
- `conversa-android-kotlin/docs/auditoria-2026-10/08-pendencias-servidor.md` (Android, notas até 2026-10-27, servidor `331083b`): S1–S42;
- contrato de referência: `conversa-android-kotlin/docs/auditoria-2026-10/01-contrato-servidor-atual.md` (o "doc 01" citado abaixo).

> **Nenhuma alteração foi feita no servidor nem no web.** Esta lista serve para planejar o trabalho no repositório `conversa` e para decidir os contornos do cliente desktop enquanto o servidor não muda.
>
> **Cliente-alvo:** o desktop novo, em Rust com a interface Iron, Windows primeiro (Linux e macOS depois). Ele fica **aberto o dia todo, residente na bandeja**, e **não usa FCM**: as mensagens chegam pelo WebSocket e a notificação é local. Por isso as pendências são lidas do ponto de vista de "um cliente sempre conectado".
>
> **Numeração estável (regra deste documento):**
> - **S1–S42 mantêm os números do Android**, que são os que o servidor já conhece.
> - As **S17–S24 do FMX** tinham os mesmos números de outras pendências do Android (colisão). Cada uma foi levada ao equivalente do Android, quando existe, ou a um **número novo a partir de S43**. O mapa está na §0. Quem ler os documentos antigos do FMX (`docs/auditoria-2026-10/`, `TODO.md`) deve traduzir os números por esse mapa: aqueles arquivos **não** foram alterados.
> - Números novos daqui em diante continuam a partir de **S50**; números nunca são reaproveitados.
>
> **Legenda.**
> - **Estado em `331083b`:** *Aberta* (nada mudou), *Parcial* (parte resolvida), *Mudou* (o código mudou e a pendência mudou de forma), *Resolvida* (fechada, com o commit), *Em espera* (depende de decisão).
> - **Impacto no desktop:** **Bloqueia** (impede uma funcionalidade P0 do desktop, ou o comportamento correto do desktop prejudica outro aparelho do usuário), *Atrapalha* (dá para contornar no cliente, com custo), *Indiferente*.
> - **Prioridade:** a ordem sugerida no servidor do ponto de vista do desktop (Alta, Média, Baixa). 🔒 marca segurança: vale para o servidor independentemente do cliente.
> - Caminhos do servidor são relativos a `conversa/`; os do web, a `conversa-web/`.

---

## 0. Mapa de numeração (FMX → número estável)

| FMX (2026-10-08) | Tema no FMX | Número estável | Por quê |
|---|---|---|---|
| S1–S16 | (as mesmas do Android) | **S1–S16** | O FMX já usava os números do Android |
| **S17** | Eventos para as **outras** conexões do próprio usuário | **S43** | A S17 do Android é outra coisa (respostas de postagem em `/conversas`) |
| **S18** | Presença ativa por conexão ("ausente") | **S18** | Equivalente. O `b8ea0c2` (2026-10-09) criou o tipo 63 `{ativo, conversa_id}`, a metade da proposta do FMX; o Android abriu a S18 com a metade que faltou (o push continua bloqueado por qualquer socket). Os dois textos estão juntos na S18 |
| **S19** | Recusa automática por um aparelho só | **S44** | A S19 do Android é o `avatar_anexo_id` do `PATCH /conversa` |
| **S20** | Validar o identificador nos conteúdos de anexo | **S45** | A S20 do Android é o chat da chamada reaproveitado |
| **S21** | Opções explícitas de *keepalive* do WebSocket | **S46** | A S21 do Android é o resumo por IA só na memória |
| **S22** | WS 2 uma vez por conexão | **S47** | A S22 do Android é o tipo 63 com conversa alheia. Relacionada à S3 (que só cita a duplicidade de passagem) |
| **S23** | Uma publicação por usuário em cada chamada (`overridePublisher`) | **S48** | A S23 do Android é a configuração do Firebase por servidor |
| **S24** | Onde o desktop descobre a versão nova | **S49** | A S24 do Android é o UnifiedPush. Relacionada à S10 (`versao_api`) |

---

## 1. Resumo

| Nº | Título | Estado em `331083b` | Impacto no desktop | Prioridade |
|---|---|---|---|---|
| S1 | Não existe push para chamada | Aberta | Atrapalha (indireto) | Baixa |
| **S2** | **Entrega do push de mensagem: por usuário, não por aparelho** | Aberta (item 3 respondido) | **Bloqueia** | **Alta** |
| S3 | Eventos e push sem contexto (`conversa_id`, `mensagem_id`) | Aberta | Atrapalha | Média |
| S4 | Segurança: `GET /anexo` sem participação, MediaMTX sem autenticação, referência sem acesso | Aberta | Atrapalha | Alta 🔒 |
| S5 | Figurinhas não servidas pelo servidor de produção | Aberta | Indiferente | Baixa |
| S6 | `DELETE /conversa` dá 500 (FK) | Aberta | Indiferente | Baixa |
| S7 | Erros 500 com a mensagem crua do Postgres | Parcial | Atrapalha | Média |
| S8 | Criação de conversa não atômica | Aberta | Atrapalha | Média |
| S9 | Marcar como visualizada é uma chamada por mensagem | Aberta | Atrapalha | Média |
| S10 | Descobrir recursos do servidor (`versao_api`) | Parcial | Atrapalha | Baixa |
| S11 | `tipo` da chamada ambíguo; criador precisa se incluir; sem WS 52 por saídas | Aberta (piorou em outubro) | Atrapalha | Média |
| S12 | Contrato publicado sem respostas, sem versão e sem CHANGELOG | Aberta (piorou em outubro) | Atrapalha | Média |
| **S13** | **JWT de 12 h sem renovação nem logout** | Aberta | **Bloqueia** | **Alta** |
| S14 | Limite de login por IP (e IP do gateway em desenvolvimento) | Aberta | Atrapalha | Média |
| S15 | Remover participante do grupo | 🆕 Resolvida, sem commit no servidor (2026-11-27) | Indiferente | Baixa |
| S16 | Prévia da conversa sem o tipo do conteúdo | Parcial | Atrapalha | Baixa |
| S17 | Respostas de postagem contam em `/conversas` e `/mensagens/novas` | Aberta | Atrapalha | Média |
| **S18** | **Push bloqueado por qualquer socket, mesmo "ausente"** (= FMX S18) | Parcial (FMX) / Aberta (Android); `331083b` mudou a conversa aberta | **Bloqueia** | **Alta** |
| S19 | `PATCH /conversa` não valida `avatar_anexo_id` | Aberta | Atrapalha | Baixa |
| S20 | Chat da chamada reaproveitado deixa de fora quem não é membro | Parcial (quase toda resolvida em `6d20ff7`) | Atrapalha (raro) | Baixa |
| S21 | Resumo e sugestão de pasta por IA só na memória | Aberta | Atrapalha | Baixa |
| S22 | Tipo 63 aceita `conversa_id` de conversa alheia | Aberta | Atrapalha | Média 🔒 |
| S23 | Configuração do cliente Firebase por servidor | Em espera (Android) | Indiferente | — |
| S24 | UnifiedPush (push sem Google) | Em espera (Android) | Indiferente | — |
| S25 | Confirmação de leitura com lista: arestas | Aberta | Atrapalha | Baixa |
| S26 | Atividades: `nova` virou `pendente` sem compatibilidade | Aberta | Indiferente | Baixa |
| S27 | Bots no status de entrega, na confirmação e nas chamadas | Aberta | Atrapalha | Média |
| S28 | Permissões de uso: arestas (encaminhar dribla; `compartilhar_tela` não conferida) | Aberta | Atrapalha | Média 🔒 |
| S29 | Ferramentas externas: o servidor chama qualquer endereço | Aberta | Indiferente | Alta 🔒 |
| S30 | Base de conhecimento: limite do documento e indexação sem aviso | Aberta | Indiferente | Baixa |
| S31 | Pastas: contagem, mensagens ocultas e pasta sem dono | Aberta | Atrapalha | Baixa |
| S32 | Pastas: WS 67 sem o que mudou e com ids não conferidos | Aberta | Atrapalha | Baixa |
| S33 | `DELETE /pasta/mensagens` com corpo JSON | Aberta | Indiferente | Baixa |
| S34 | WS 66 sai antes de a conta estar gravada | Aberta | Atrapalha | Baixa |
| S35 | Migração 054: `usuarios` virou `permissoes` sem aviso | Aberta | Indiferente | Baixa |
| S36 | Localização: mapa, endereço e rota em serviços públicos | Aberta | Atrapalha | Média 🔒 |
| S37 | Localização: validação recusa `null` e não diz o campo | Aberta | Atrapalha | Baixa |
| S38 | Espaço usado conta uploads não concluídos | Aberta | Indiferente | Baixa |
| S39 | Testes de IA mandam o token salvo ao endereço digitado | Aberta | Indiferente | Alta 🔒 |
| S40 | Ramal SIP pelo administrador: sem aviso, senha reaproveitada, senhas na auditoria | Aberta | Atrapalha | Média 🔒 |
| S41 | TURN por UDP anunciado sempre, sem como desligar | Aberta | Atrapalha | Média |
| S42 | Sugestão de pasta pela IA: ignoradas só no cliente, sem limite | Aberta | Atrapalha | Baixa |
| S43 | Eventos para as outras conexões do próprio usuário (FMX S17) | Parcial | Atrapalha (forte no desktop) | Média |
| S44 | Recusa automática por um aparelho só (FMX S19) | Aberta | Atrapalha | Média |
| S45 | Validar o identificador nos conteúdos de anexo (FMX S20) | Aberta | Atrapalha | Alta 🔒 |
| S46 | Opções explícitas de *keepalive* do WebSocket (FMX S21) | Aberta | Indiferente | Baixa |
| S47 | WS 2 uma vez por conexão (FMX S22) | Aberta | Atrapalha | Média |
| S48 | Uma publicação por usuário em cada chamada (FMX S23) | Aberta (agravada pelo web `d244fc8`) | Atrapalha | Média |
| S49 | Onde o desktop descobre a versão nova (FMX S24) | Aberta | Indiferente | Baixa |
| S50 🆕 | O `PUT /mensagem` sem chave de idempotência | Aberta | Atrapalha (raro) | Baixa |
| S51 🆕 | O anexo pendente ou que falhou não ganha outra URL de envio | Aberta | Atrapalha | Média |
| S52 🆕 | O conteúdo da imagem sem o tamanho dela | Aberta | Atrapalha | Baixa |
| S55 🆕 | O "gravando áudio" não tem o "parou" | Aberta | Indiferente | Baixa |
| S56 🆕 | O vídeo sem a prévia, o tamanho e a duração | Aberta | Atrapalha | Baixa |
| S57 🆕 | Sem o "silenciar a conversa" (o mudo por conversa) | Aberta | Atrapalha | Baixa |
| S62 🆕 | O 53 e o 54 a mim mesmo não dizem de qual aparelho vieram | Aberta | Atrapalha | Média |
| S64 🆕 | O 51 não diz o tipo da chamada nem o nome de quem liga | Aberta | Atrapalha | Baixa |
| S65 🆕 | O período do `GET /chamadas` é em dias UTC | Aberta | Indiferente (contornada) | Baixa |

**Nenhuma pendência fechou por completo desde as listas de origem.** O que andou (detalhes em cada item):
- `b8ea0c2` (2026-10-09): presença com ativo/ausente/offline e o tipo 63 — resolve a **metade da FMX S18**; e `GET /recursos` — S10 em parte.
- `ef13c22` (2026-10-15): `GET /recursos` ganhou `conhecimento` e surgiu `GET /cadastro` público — S10 em parte.
- `6d20ff7` (2026-10-13): chat da chamada volta a ser um grupo novo — **S20 quase toda**.
- `ac710eb` (2026-10-16): a localização ganhou texto na prévia — S16 em parte.
- `be17b8e` (2026-10-18): saiu o "segundo `PUT /sip`" que dava 500 — um caso da S7.
- `331083b` (2026-10-22): a conexão **parada** continua com a conversa aberta. **Não mexe no push** (S2/S18 continuam iguais), mas muda o contorno do desktop (§2) e amplia o alcance da S22.
- Entre `b104db8` e `331083b` só mudou `src/websocket.ts` (`git diff --stat b104db8 331083b`): as evidências das S19–S42 do Android continuam valendo.

---

## 2. As bloqueantes do desktop (S2 + S18 e S13) e o contorno combinado

As três foram chamadas de bloqueantes pelo FMX e continuam assim no `331083b`.

### 2.1 Por que bloqueiam

- **S2 + S18 — push suprimido pelo desktop conectado.** O servidor guarda as conexões **por usuário** (`src/websocket.ts:45`) e só manda push se o usuário não tiver **nenhuma** conexão (`src/notificacoes.ts:71`, `src/websocket.ts:178-180`). Estar "ausente" pelo tipo 63 não muda isso: `usuarioConectado` não olha a presença. Um desktop na bandeja o dia todo deixa o **celular** (que em segundo plano depende do push) e o **web com a aba fechada** sem notificação de mensagem nenhuma, sem que saibam que perderam avisos. Consertar a reconexão do desktop sem S2/S18 **piora** o celular.
- **Agravante novo encontrado nesta revalidação:** o socket só confere o token **no login da conexão** (`src/websocket.ts:121-132`). Depois que o JWT vence (12 h, S13), a conexão continua aberta e continua contando como "conectado". Um desktop esquecido aberto com a sessão vencida **não consegue ler nada pela REST (401) e continua bloqueando o push** de todos os aparelhos.
- **S13 — sessão de 12 h.** `exp: '12h'` (`src/autenticacao.ts:6`), sem rota de renovação nem de logout (`src/rotas.ts:41-52`). O desktop fica aberto mais de 12 h todo dia: sem *refresh token*, ou ele guarda a senha para relogar sozinho (o que a regra de segurança do projeto proíbe), ou pede login diariamente.

### 2.2 Contorno combinado no cliente (enquanto o servidor não muda)

Mantém as decisões D11 e D13 do FMX (`docs/auditoria-2026-10/`, ADR 0001), que precisam ser reconfirmadas para o cliente Rust (ver §6).

1. **Uma conexão WebSocket por instância do app.** Janelas extras (conversa destacada, chamada) usam o mesmo socket e o mesmo cache; cada conexão a mais também conta para suprimir o push e recebe cópias do WS 2 (S47).
2. **Presença pelo tipo 63** (`src/websocket.ts:100-111`), como o web (`17c49a4`):
   - `ativo:true` com a janela **visível** (não minimizada nem escondida na bandeja), a sessão do Windows desbloqueada e entrada do usuário nos últimos **30 s** (`GetLastInputInfo`);
   - `conversa_id` = a conversa aberta **enquanto a janela estiver visível**, mesmo parada;
   - janela minimizada, escondida na bandeja ou sessão bloqueada → **`conversa_id: null`**. Desde o `331083b`, a conexão parada continua "nesta conversa" (`src/websocket.ts:323-330`): sem o `null`, o usuário aparece com a conversa aberta o dia todo.
   - Mandar só quando o conteúdo muda (o web não repete).
3. **Fechar o WebSocket** (é o único jeito de liberar o push dos outros aparelhos):
   - ao bloquear a sessão (`WTS_SESSION_LOCK`), ao suspender (`PBT_APMSUSPEND`) e depois de **10 min** sem entrada (D13 do FMX = D14 do doc 07);
   - **na hora do primeiro 401** (sessão vencida), antes de qualquer outra coisa;
   - reabrir ao desbloquear, ao retomar e na primeira entrada do usuário, com a sequência de reconexão do doc 01 §6.7 (login do socket, presença, `/contatos/presenca`, `/atividades/novas`, `/chamadas/pendentes`, `/mensagens/novas`, `/conversas`, `/usuario/contatos`).
   - Linux/macOS (depois): os mesmos eventos pelo logind (`Lock`, `PrepareForSleep`, pelo D-Bus) e pelas notificações do `NSWorkspace`.
4. **Com o socket fechado:** *polling* REST a cada 30–60 s de `/mensagens/novas?desde=`, `/chamadas/pendentes` e `/atividades/novas`, com notificação local. Fica sem tempo real enquanto o usuário está longe, o que é aceitável. Para os contatos, o usuário aparece offline (com o visto por último), o que é verdadeiro.
5. **Avisar o usuário** nas configurações: "Com o Conversa aberto e em uso neste computador, o celular não recebe notificações". Opcional: deixar escolher o tempo da regra dos 10 min.
6. **Sessão (S13):**
   - **não guardar a senha** (D11 e a regra de segurança do `CLAUDE.md`: nem em texto, nem com cifra reversível). O que se guarda é só a **sessão** (o token), no cofre do sistema: DPAPI/Gerenciador de Credenciais no Windows; Secret Service no Linux; Keychain no macOS;
   - ler o `exp` do JWT e, ~15 min antes, avisar pela bandeja ("Sua sessão vence às hh:mm"). Ao vencer, fechar o socket (item 3) e pedir login. Sem *refresh token*, um login por dia é inevitável;
   - mandar sempre o `dispositivo_id` salvo no login: sem ele, cada login cria um dispositivo novo (`src/usuarios.ts:53-66`);
   - nunca relogar em laço (S14).

### 2.3 O que pedir ao servidor

- **S2/S18:** associar cada conexão ao dispositivo (`{tipo:1, token, dispositivo_id}`) e mandar push aos dispositivos **sem conexão ativa** (`ativo` pelo tipo 63); ou, no mínimo, mandar push quando o estado real do usuário não é `ativo`. Fechar (ou parar de contar) a conexão cujo token venceu.
- **S13:** *refresh token* rotativo, por dispositivo, revogável no logout (`POST /api/token/renovar`) e um `POST /api/logout` que também limpe o `token_fcm` do dispositivo.

---

## 3. Detalhe de cada pendência

### S1 · Não existe push para chamada

- **Origem:** Android S1 (bloqueante lá); FMX S1 (média). **Estado:** Aberta.
- **Problema:** chamada só chega pelo WS 51; não há push de chamada nem de "chamada encerrada".
- **Evidência:** `src/chamadas.ts:89-112` (`iniciarChamada`) e `:305-313` (`adicionarUsuarioChamada`) só chamam `notificarMembrosChamada` (`src/notificacoes.ts:25-39`); o `enviarPush` (`src/fcm.ts:30-35`) só é usado em `src/notificacoes.ts:73` (mensagem).
- **Efeito no desktop:** *Atrapalha (indireto).* O desktop não usa FCM: aberto, toca pelo WS 51; fechado, não toca (como qualquer desktop). O efeito é no celular: sem S1 (e com S2/S18), o desktop vira o único aparelho que avisa.
- **Contorno no cliente:** ao abrir e a cada reconexão, `GET /chamadas/pendentes` (`src/chamadas.ts:371-389`), tocando só as recentes (o web trata como perdida a pendente com mais de 25 s, `src/stores/call.ts:2072` do web); com o socket fechado (§2.2), incluir `/chamadas/pendentes` no *polling*.
- **Pedido ao servidor:** push *data-only* de alta prioridade e TTL curto ao iniciar e ao adicionar alguém (`{"tipo":"chamada","chamada_id",…}`) para quem não tem conexão ativa, e push de "encerrada/cancelada".

### S2 · **Bloqueante** · Entrega do push de mensagem

- **Origem:** Android S2 (bloqueante); FMX S2 (bloqueante). **Estado:** Aberta nos itens 1 e 2; item 3 respondido.
- **Problema e evidência:**
  1. **Sem prioridade Android:** `src/fcm.ts:30-35` só define `webpush.headers.Urgency`. *Indiferente* para o desktop.
  2. **"Conectado" é por usuário:** `src/notificacoes.ts:71` (`!usuarioConectado(usuario_id)`), `src/websocket.ts:45` e `:178-180`. A conexão não sabe de dispositivo: o login do socket é só `{tipo:1, token}` (`src/websocket.ts:121-140`).
  3. **Vários aparelhos ativos por usuário — respondido: suportado.** O login reaproveita o dispositivo do próprio usuário ou cria outro, sem desativar os demais (`src/usuarios.ts:53-71`); o push sai uma vez por `token_fcm` ativo (`src/notificacoes.ts:56-66`). Nenhuma rota põe `dispositivo.ativo = false` (o login só lê, `:68-70`).
- **Efeito no desktop:** **Bloqueia** (§2.1), inclusive com a sessão vencida (o socket não reconfere o token).
- **Contorno no cliente:** §2.2 (presença, fechar o socket ao bloquear/suspender/10 min parado/401, *polling* com o socket fechado).
- **Pedido ao servidor:** §2.3; mais `android: { priority: 'high' }` para o Android.

### S3 · Eventos e push sem contexto suficiente

- **Origem:** Android S3; FMX S3. **Estado:** Aberta.
- **Problema:** o WS 2 é `{tipo:2, titulo, mensagem}`, sem `conversa_id` nem `mensagem_id`; o push é `{titulo, mensagem, conversa}`.
- **Evidência:** `src/websocket.ts:182-184`; `src/fcm.ts:33`.
- **Efeito no desktop:** *Atrapalha.* A cada WS 2 o desktop precisa de `GET /mensagens/novas` para saber de onde veio, e não consegue deduplicar as cópias (S47) nem montar a notificação local com o nome do grupo sem outra consulta.
- **Contorno no cliente:** tratar o WS 2 como "há novidade": agrupar os WS 2 que chegam em até ~500 ms e fazer **um** `GET /mensagens/novas?desde=<cursor>`; a notificação local usa o `conversa_id` e o `mensagem_id` dessa resposta (chave para não repetir som e toast).
- **Pedido ao servidor:** incluir `conversa_id`, `mensagem_id`, `remetente_id`, `conversa_tipo` e `conversa_descricao` no WS 2 e no push.

### S4 · Segurança

- **Origem:** Android S4; FMX S4 (alta). **Estado:** Aberta nos três itens originais.
- **Problema e evidência:**
  1. **`GET /anexo?identificador=`** devolve a URL assinada sem conferir se o usuário participa de alguma conversa com o anexo: `src/rotas.ts:164` → `src/anexos.ts:68-83` (`urlAnexo` nem recebe o usuário). O mesmo em `GET /anexo/existe` (`src/anexos.ts:60-66`) e `POST /anexo/confirmar` (`:124-136`).
  2. **MediaMTX sem autenticação:** `bin/mediamtx/mediamtx.docker.yml:26-38` ("Permite qualquer stream sem autenticacao"; sem `authMethod`), e o nginx repassa `/webrtc/` sem `auth_request` (`bin/nginx/nginx.conf:135-140`). O caminho `call-<chamada>-u-<usuario>` é previsível (ids sequenciais).
  3. **`mensagem_referencia`** não confere o acesso à mensagem referenciada: `src/mensagens.ts:353-356` só confere o tipo, e `:404-412` grava o vínculo. Com o encaminhamento, isso também dribla as permissões de uso (S28, item 1).
  4. Os itens 4–6 do Android apontam para S29, S39, S36 e S40.
- **Efeito no desktop:** *Atrapalha* (privacidade, sem contorno real). **Agravado no desktop:** compartilhar a tela é um recurso de desktop (CHA-02/CHA-15), e qualquer usuário logado que acerte o caminho assiste à mídia — inclusive a tela compartilhada, que vai no mesmo caminho do usuário.
- **Contorno no cliente:** nenhum de verdade. Não tratar a chamada nem o anexo como privados; não compartilhar a tela por padrão (só por ação explícita, com aviso visível de que está compartilhando); cachear anexos pelo identificador validado (S45).
- **Pedido ao servidor:** (1) conferir a participação em `GET /anexo` (há alguma mensagem visível ao usuário com aquele conteúdo, ou é o avatar de alguém); (2) `authMethod: http` no MediaMTX apontando para a API (ou JWT), com um token de chamada emitido em `/chamada/entrar`/`/chamada/iniciar`, e o cliente manda `Authorization: Bearer` no WHIP/WHEP; (3) conferir o acesso à mensagem referenciada.

### S5 · Figurinhas não são servidas pelo servidor de produção

- **Origem:** Android S5; FMX S5. **Estado:** Aberta.
- **Evidência:** `bin/web/` não tem `figurinhas/` (só `assets`, `chat-popup.html`, `index.html`…).
- **Efeito no desktop:** *Indiferente.* O desktop embute as animações. Desde o web `d202c06` o catálogo é o pacote `noto` (55, CC BY 4.0): ids antigos (`basico/`, `rostos/`, `coisas/`) mostram só "Figurinha".
- **Contorno no cliente:** embutir o catálogo `noto` e cair em "Figurinha" para id desconhecido.
- **Pedido ao servidor:** publicar `/figurinhas/` no build do web, ou servir o catálogo pela API.

### S6 · `DELETE /api/conversa` não funciona

- **Origem:** Android S6; FMX S6. **Estado:** Aberta.
- **Evidência:** `src/conversas.ts:74-77` faz `excluir(sql, 'conversa', …)`; `conversa_usuario`, `mensagem` e `mensagem_status` têm FK sem *cascade* (`migracoes/000.sql:36`, `:47`, `:68`) → 500.
- **Efeito no desktop:** *Indiferente.* Não usar a rota; "sair da conversa" é `DELETE /conversa/usuario`.
- **Pedido ao servidor:** remover a rota ou implementar exclusão lógica.

### S7 · Erros 500 com a mensagem crua do Postgres

- **Origem:** Android S7; FMX S7. **Estado:** Parcial — saiu o "segundo `PUT /sip`" (`be17b8e`); o resto continua.
- **Evidência:**
  - `dispositivo` com `nome`/`modelo` até 50 e `versao_so`/`plataforma` até **15** (`migracoes/002.sql:4-7`), sem `maxLength` no esquema (`src/esquemas.ts:38`);
  - e-mail repetido no cadastro e no `PUT /usuario/novo` (`src/usuarios.ts:111-123` só confere o login);
  - `salvarSipUsuario` sem `maxLength` (`src/esquemas.ts:181-195`);
  - `PATCH /parametros` acima de 5000 caracteres.
  - Os erros não tratados viram `{error: <texto do Postgres>}` com 500 (`src/app.ts:74-76`).
- **Efeito no desktop:** *Atrapalha.* Mensagens de erro ruins; o registro do dispositivo quebra se o desktop mandar `versao_so` longo (ex.: "Windows 11 Pro 10.0.22621").
- **Contorno no cliente:** `plataforma` = `Windows`/`Linux`/`macOS`; `versao_so` só com o número (ex.: `10.0.22621`, até 15); `nome`/`modelo` cortados em 50; validar os tamanhos antes de enviar; tratar 500 como "erro do servidor" sem mostrar o texto cru.
- **Pedido ao servidor:** `maxLength` nos esquemas; `unique_violation` → 409 e `foreign_key_violation` → 400/404, em português.

### S8 · Criação de conversa não atômica

- **Origem:** Android S8; FMX S8. **Estado:** Aberta.
- **Evidência:** `PUT /conversa` só aceita `{descricao, tipo}` (`src/esquemas.ts:65`, `src/conversas.ts:45-53`); os membros entram um a um por `PUT /conversa/usuario` (`src/conversas.ts:254-266`).
- **Efeito no desktop:** *Atrapalha.* Uma falha no meio deixa grupo órfão ou incompleto (o FMX antigo já deixava, doc 04 #60).
- **Contorno no cliente:** criar, incluir os membros em sequência e, se algum falhar, mostrar quem ficou de fora e oferecer "tentar de novo" (ou sair do grupo recém-criado); para a direta, procurar a existente em `/conversas` antes de criar.
- **Pedido ao servidor:** `PUT /conversa {descricao, tipo, usuarios:[ids]}` transacional e `PUT /conversa/direta {usuario_id}` que devolve a existente ou cria.

### S9 · Marcar como visualizada é uma chamada por mensagem

- **Origem:** Android S9; FMX S9. **Estado:** Aberta.
- **Evidência:** `POST /mensagem/visualizar {conversa, mensagem}` (`src/esquemas.ts:94`, `src/mensagens.ts:979-994`).
- **Efeito no desktop:** *Atrapalha.* Abrir uma conversa com 200 não lidas são 200 requisições, e cada uma gera um WS 3 aos outros membros.
- **Contorno no cliente:** marcar só as visíveis na tela, numa fila com poucas requisições simultâneas; postagens por `POST /postagem/visualizar` (marca as respostas de uma vez).
- **Pedido ao servidor:** `POST /mensagem/visualizar {conversa, ate_mensagem}` ou `{conversa, mensagens:[ids]}`.

### S10 · Descobrir recursos do servidor

- **Origem:** Android S10; FMX S10. **Estado:** Parcial (`b8ea0c2`, `ef13c22`).
- **Evidência:** `GET /recursos` devolve só `{transcricao, ia, conhecimento}` (`src/parametros.ts:42-44`); o OpenAPI diz sempre `version: '1.0.0'` (`src/app.ts:51`). Pode vir `ia:false, conhecimento:true`.
- **Efeito no desktop:** *Atrapalha (pouco).* Dá para esconder "Transcrever" e as funções de IA; não há como saber a versão da API para avisar "atualize o app" depois de uma mudança incompatível (S12).
- **Contorno no cliente:** ler `GET /recursos` depois do login e a cada reconexão; ler cada chave de forma independente; tolerar chaves a mais.
- **Pedido ao servidor:** `versao_api` (e `sip`/`gravacao`, se fizer sentido) em `/recursos`; ver também S49.

### S11 · Ambiguidade do `tipo` da chamada

- **Origem:** Android S11; FMX S11. **Estado:** Aberta, e piorou em outubro (`6d20ff7`, `ef13c22`).
- **Evidência:**
  - sem `tipo`, o servidor deduz pela quantidade (`src/chamadas.ts:91`), e o mesmo `tipo` decide a permissão (`:92`) e a regra de status (`:536-541`);
  - `POST /chamada/video` troca `tipo 1 → 2` no meio da chamada (`:362`), mudando a regra;
  - quem liga precisa se incluir em `usuarios` (`:101-105`); chamada só consigo mesmo → 500 "Chamada não encontrada!" (`src/notificacoes.ts:33-35`);
  - terminar porque o último saiu não manda WS 52 (`src/chamadas.ts:216-227` só manda o 55).
- **Efeito no desktop:** *Atrapalha.* O cliente precisa mandar o `tipo` sempre e decidir o fim pela própria conta.
- **Contorno no cliente:** sempre mandar `tipo` (1 áudio, 2 vídeo) e incluir o próprio id em `usuarios`; tratar WS 55 + `GET /chamada/dados` como possível fim; em grupo, não supor que a primeira saída encerra.
- **Pedido ao servidor:** separar `midia` de `modo`, incluir o criador automaticamente e emitir o 52 em todo encerramento.

### S12 · Contrato publicado

- **Origem:** Android S12; FMX S12. **Estado:** Aberta, e piorou (`ef13c22`, `ac710eb`, `be17b8e`, `383eaaa` trouxeram mudanças incompatíveis sem versão: `nova`→`pendente`, código `usuarios` removido, `PUT`/`PATCH /sip` removidos, `urls` do `/ice` virou lista).
- **Evidência:** o OpenAPI (`src/app.ts:49-55`) descreve corpo e consulta, mas nenhuma resposta (`src/esquemas.ts` só tem `body`/`query`); o WebSocket e o push não estão nele; não há `CHANGELOG-API.md` no repositório.
- **Efeito no desktop:** *Atrapalha.* Os DTOs são escritos à mão; uma mudança de resposta só aparece em produção.
- **Contorno no cliente:** DTOs tolerantes (`#[serde(default)]`, campos desconhecidos ignorados, `urls` como texto **ou** lista); testes de contrato contra o servidor de desenvolvimento; a cada semana, `git log` do servidor e do web (como no FMX).
- **Pedido ao servidor:** `response` nos esquemas, `CHANGELOG-API.md` e versão da API em `/recursos`.

### S13 · **Bloqueante** · JWT sem renovação

- **Origem:** Android S13; FMX S13 (bloqueante). **Estado:** Aberta.
- **Evidência:** `exp: '12h'` (`src/autenticacao.ts:4-6`); só `POST /login` emite token (`src/rotas.ts:41-44`); não há renovação nem logout; o socket só confere o token no login (`src/websocket.ts:121-132`).
- **Efeito no desktop:** **Bloqueia** (§2.1).
- **Contorno no cliente:** §2.2, item 6, e fechar o socket no primeiro 401 (§2.2, item 3).
- **Pedido ao servidor:** §2.3.

### S14 · Limite de login por IP

- **Origem:** Android S14; FMX S14. **Estado:** Aberta.
- **Evidência:** 10/min com rajada de 5 (`bin/nginx/nginx.conf:74`, `:97-100`); o IP real só vem do `X-Forwarded-For` de 172.16.0.0/12 (`:29-31`): em desenvolvimento, sem a borda, todos chegam com o IP do gateway do Docker. A recusa é 503 em HTML.
- **Efeito no desktop:** *Atrapalha.* Um desktop relogando em laço (por exemplo, ao acordar o PC) bloqueia o login de todos da mesma rede.
- **Contorno no cliente:** nunca relogar em laço (401 → login → 401); espera crescente; tratar 503 sem JSON como "aguarde"; conferir o `Content-Type` antes de ler o erro.
- **Pedido ao servidor:** limitar também por login, não só por IP.

### S15 · Remover participante do grupo

- **Origem:** Android S15; FMX S15. **Estado:** 🆕 Resolvida em 2026-11-27, **sem commit** no `conversa` nem no `conversa-web` (esperando o responsável; registro `2026-11-27-06`).
- **Evidência (antes):** `src/autorizacao.ts:17-26` (só a auto-remoção); `src/conversas.ts:274-277`. O web mostrava "Remover" para os outros (sempre 403).
- **O que mudou:** `validarRemocaoConversaUsuario` aceita o próprio vínculo e, no grupo (tipo 2), o de outro quando quem pede é o `conversa.criado_por` e ainda é membro (a regra do comentário do código e a do "dono do grupo" que já encerra votações, `src/enquetes.ts`); o resto, 403 "Só quem criou o grupo remove outros participantes.". O `excluirMembro` manda o WS 40 aos que ficam e a quem foi removido. O `GET /conversa/usuarios` traz `criador` em cada membro. O web esconde o "Remover" de quem não criou. Testes no `tests/conversas.test.ts` e no `tests/websocket.test.ts`.
- **O que fica:** o grupo antigo com `criado_por` nulo (a coluna veio na migração 013 sem preencher as linhas antigas) e o grupo cujo criador saiu ficam sem ninguém que remova os outros. Preencher o `criado_por` antigo (pela auditoria, por exemplo) é migração com dados: para o responsável decidir.
- **Efeito no desktop:** o "Remover" no painel do grupo, só para quem criou, com a confirmação.

### S16 · Prévia da conversa sem o tipo do conteúdo

- **Origem:** Android S16; FMX S16. **Estado:** Parcial — `ac710eb` deu texto à localização.
- **Evidência:** `src/conversas.ts:156-164`: arquivo (3), áudio (4), gravação (5) e chamada (6) dão `''`.
- **Efeito no desktop:** *Atrapalha (pouco).* A lista não diz se foi áudio, arquivo ou chamada perdida.
- **Contorno no cliente:** com texto vazio e mensagem não oculta, mostrar "Anexo ou chamada" (como o Android); a conversa aberta usa o conteúdo real.
- **Pedido ao servidor:** `ultima_mensagem_tipo` em `GET /conversas`.

### S17 · Respostas de postagem contam como mensagens do fluxo em `/conversas` e `/mensagens/novas`

- **Origem:** Android S17 (`12cf0cf`). **Estado:** Aberta.
- **Evidência:** `GET /conversas` não filtra `postagem_id` na última mensagem (`src/conversas.ts:167-179`) nem na contagem de não lidas (`:191-205`); `GET /mensagens/novas` também não (`src/mensagens.ts:1067-1084`).
- **Efeito no desktop:** *Atrapalha.* A notificação local e o contador apontam para uma mensagem que não aparece no fluxo da conversa; o contador só zera com `POST /postagem/visualizar`.
- **Contorno no cliente:** quando o `mensagem_id` de `/mensagens/novas` não estiver no fluxo, tratar como resposta de postagem (abrir a conversa na postagem e marcar pelo `POST /postagem/visualizar`).
- **Pedido ao servidor:** filtrar `postagem_id is null` e somar à parte as respostas não lidas, ou devolver `postagem_id` da linha.

### S18 · **Bloqueante** · Push bloqueado por qualquer socket, mesmo "ausente" (= FMX S18)

- **Origem:** FMX S18 ("presença ativa por conexão") e Android S18 (`b8ea0c2`). **Estado:**
  - **Parcial** para a FMX S18: o `b8ea0c2` criou o que o FMX pedia — o tipo 63 `{ativo, conversa_id}` por conexão (`src/websocket.ts:100-111`), os estados ativo/ausente/offline juntando as conexões (`:317-331`), o WS 60 com `estado` e `visto_em` (`:345-408`) e "aparecer offline" (`:333-341`);
  - **Aberta** para a Android S18: o push continua usando `usuarioConectado` (`src/notificacoes.ts:71`), que não olha a presença.
  - **Mudou em `331083b`:** a conexão parada (`ativo:false`) continua contando a conversa aberta (`src/websocket.ts:326-328`); a pessoa só sai da conversa com `conversa_id: null` ou ao fechar a conexão. O push não mudou.
- **Efeito no desktop:** **Bloqueia** (§2.1). Mandar `ativo:false` deixa o desktop "ausente" para os contatos, mas **não libera o push** do celular.
- **Contorno no cliente:** §2.2, itens 2 a 4 (o `conversa_id: null` ao esconder é obrigatório desde o `331083b`).
- **Pedido ao servidor:** §2.3 (push pelo estado real ou, melhor, por dispositivo).

### S19 · `PATCH /conversa` não valida `avatar_anexo_id`

- **Origem:** Android S19 (`b8ea0c2`). **Estado:** Aberta.
- **Evidência:** `src/conversas.ts:56-72` grava o id sem conferir existência, tipo (2) nem `upload_status`; id inexistente → 500 de FK. `PATCH /usuario` igual; só o `PUT /usuario/novo` confere.
- **Efeito no desktop:** *Atrapalha (pouco).*
- **Contorno no cliente:** só mandar o id devolvido pelo upload de uma imagem já confirmada (`POST /anexo/confirmar`).
- **Pedido ao servidor:** conferir anexo existente, tipo 2 e concluído; 400/404 em português.

### S20 · Chat da chamada reaproveitado deixa de fora quem não é membro

- **Origem:** Android S20 (`a40fd47`). **Estado:** Parcial — quase toda resolvida em `6d20ff7` (o chat voltou a ser um grupo novo).
- **Evidência do que resta:** ligação feita **dentro do chat de outra ligação**, com todos já membros, reaproveita o chat (`src/chamadas.ts:254-260`); o `{acao:"chat"}` vai a todos os participantes, qualquer status (`:277-284`); quem entra depois não é incluído nesse caso (`:290-299`, `conversa_chat_id is distinct from conversa_id`).
- **Efeito no desktop:** *Atrapalha (raro).* O painel da chamada aponta para um chat que a pessoa não abre (403).
- **Contorno no cliente:** se `GET /mensagens` do chat der 403, esconder o botão do chat da chamada.
- **Pedido ao servidor:** incluir quem entra depois também no chat reaproveitado (é sempre um grupo de chamada), ou mandar o `{acao:"chat"}` só aos membros.

### S21 · Resumo por IA e sugestão de pasta só na memória

- **Origem:** Android S21 (`b8ea0c2`, `b104db8`). **Estado:** Aberta.
- **Evidência:** `Map` com 30 min em `src/resumos.ts:34-35` e `src/sugestoesPastas.ts:34-35`; limpeza só no próximo pedido (`src/resumos.ts:80-97`; `src/sugestoesPastas.ts:72-77`); sem evento ao concluir.
- **Efeito no desktop:** *Atrapalha (pouco).* Reiniciar a API dá 404 no meio do *polling*.
- **Contorno no cliente:** tratar o 404 como "peça de novo"; guardar o último resumo localmente (como o web, no IndexedDB), apagando ao sair da conta (ver W2).
- **Pedido ao servidor:** guardar numa tabela e avisar a conclusão por WebSocket.

### S22 · Tipo 63 aceita `conversa_id` de conversa alheia 🔒

- **Origem:** Android S22 (`b8ea0c2`). **Estado:** Aberta; o `331083b` amplia o alcance (a conexão parada também conta).
- **Evidência:** `src/websocket.ts:100-108` guarda qualquer inteiro > 0 sem conferir participação; `notificarNaConversa` manda o WS 63 a todos os membros dessa conversa (`:410-417`).
- **Efeito no desktop:** *Atrapalha.* Qualquer conta pode aparecer "nesta conversa" para os membros de uma conversa alheia.
- **Contorno no cliente:** ignorar WS 63 de quem não está em `GET /conversa/usuarios` daquela conversa.
- **Pedido ao servidor:** conferir `conversa_usuario` antes de aceitar o `conversa_id`.

### S23 · Configuração do cliente Firebase por servidor (Android)

- **Origem:** Android S23 (ADR 0002 do Android). **Estado:** Em espera (decisão do Android).
- **Efeito no desktop:** *Indiferente* (sem FCM).

### S24 · UnifiedPush (Android)

- **Origem:** Android S24 (ADR 0002, opção B). **Estado:** Em espera.
- **Efeito no desktop:** *Indiferente.* Se um dia houver push sem Google, o mesmo endereço por dispositivo poderia servir a um desktop fechado; não é necessário para o desktop residente.

### S25 · Confirmação de leitura com lista: arestas

- **Origem:** Android S25 (`6d20ff7`, `ef13c22`). **Estado:** Aberta.
- **Evidência:** WS 65 a todos na hora, mesmo numa agendada (`src/mensagens.ts:1158-1161`); atividade com a data de agora (`:1157`, `null`); `pode_confirmar` sem olhar `excluida_em` (`:136`) enquanto `confirmar` recusa (`:1095-1097`); quem sai fica na lista.
- **Efeito no desktop:** *Atrapalha (pouco).* Botão que dá erro, contagem que não fecha, texto de agendada vazando na tela de atividades.
- **Contorno no cliente:** esconder "Confirmar" em mensagem oculta; ignorar WS 65 de mensagem que o cliente ainda não tem.
- **Pedido ao servidor:** as quatro propostas do Android (WS 65 só ao autor na agendada; `pode_confirmar=false` com `excluida_em`; tirar quem saiu; `criado_em = coalesce(visivel_em, agora)`).

### S26 · Atividades: `nova` virou `pendente` sem compatibilidade

- **Origem:** Android S26 (`ef13c22`). **Estado:** Aberta.
- **Evidência:** `pendente` em `src/atividades.ts:170`, `:192`; `POST /atividades/vistas` só grava a data (`:255-258`); `POST /atividade/concluir` responde `{sucesso:true}` mesmo para id alheio (`:114-120`).
- **Efeito no desktop:** *Indiferente.* O desktop novo nasce no contrato atual (`pendente`, `/atividade/concluir`, `/atividades/reacoes-vistas`).
- **Contorno no cliente:** não confiar no `{sucesso:true}`: reler `GET /atividades/novas` depois de concluir.
- **Pedido ao servidor:** 404 para id inexistente ou alheio; registrar a mudança no CHANGELOG (S12).

### S27 · Bots no status de entrega, na confirmação e nas chamadas

- **Origem:** Android S27 (`ef13c22`, `ac710eb`). **Estado:** Aberta.
- **Evidência:** o bot só marca `visualizada` a mensagem que o chamou e nunca `recebida` (`src/bots.ts:700-705`); a lista padrão de confirmação inclui bots (`src/mensagens.ts:86-97`); ligar para bot não é recusado (`src/chamadas.ts:89-112`); excluir bot tira dos grupos sem WS 40 (`src/bots.ts:240-266`).
- **Efeito no desktop:** *Atrapalha.* Tiques "recebida por todos" nunca aparecem em grupo com bot.
- **Contorno no cliente:** como o Android (FC-221): lista explícita de confirmação sem bots; não oferecer ligar para bot; marcar bots pelos contatos (`bot: true`).
- **Pedido ao servidor:** as cinco propostas do Android.

### S28 · Permissões de uso: arestas 🔒

- **Origem:** Android S28 (`ef13c22`, `ac710eb`, `b104db8`, `be17b8e`). **Estado:** Aberta.
- **Evidência principal:**
  - encaminhar só pede `encaminhar` e volta (`src/mensagens.ts:283-286`), com os conteúdos vindos do cliente;
  - `emoji` por `\p{Extended_Pictographic}` (`:275`, `:292`);
  - **`compartilhar_tela` não é conferida no servidor:** o sinal 57 só confere a participação na chamada (`src/websocket.ts:113-119`, `:276-297`), e `cores`/`config_chamadas` são declaradas só para a página (`src/permissoes.ts:35-46`);
  - `ogg` conta como vídeo (`src/mensagens.ts:276`);
  - modo aberto (`src/permissoes.ts:70-72`).
- **Efeito no desktop:** *Atrapalha.* Compartilhar a tela é recurso do desktop: o servidor não impede, então a regra fica só no cliente.
- **Contorno no cliente:** ler `GET /usuario/permissoes` no login e a cada reconexão e esconder o que falta (inclusive "Compartilhar tela"); tratar 403 como "permissão retirada" e reler a lista (não há evento, item 7).
- **Pedido ao servidor:** as nove propostas do Android; para o desktop, principalmente (1) copiar os conteúdos da original no encaminhamento, (5) conferir `compartilhar_tela` no `{acao:'tela'}` e (7) um evento ao mudar as permissões.

### S29 · Ferramentas externas: o servidor chama qualquer endereço 🔒

- **Origem:** Android S29 (`ef13c22`). **Estado:** Aberta.
- **Evidência:** `src/ferramentas.ts:74-91` só exige http/https; o pedido sai de dentro do Docker (`:226`).
- **Efeito no desktop:** *Indiferente* para o cliente (é administração). Prioridade alta pelo servidor.
- **Pedido ao servidor:** recusar endereços internos depois de resolver o DNS, ou lista de domínios permitidos.

### S30 · Base de conhecimento: limite e indexação sem aviso

- **Origem:** Android S30 (`ef13c22`). **Estado:** Aberta.
- **Evidência:** 2 milhões de caracteres no servidor (`src/conhecimento.ts:21`) contra 1 MB no nginx (`bin/nginx/nginx.conf:24`); fila só na memória (`src/conhecimento.ts:133-137`).
- **Efeito no desktop:** *Indiferente* (só administração).
- **Pedido ao servidor:** alinhar os limites; recolocar na fila ao subir a API; avisar o fim.

### S31 · Pastas: contagem, mensagens ocultas e pasta sem dono

- **Origem:** Android S31 (`ac710eb`). **Estado:** Aberta.
- **Evidência:** a contagem é o `count` de `pasta_mensagem` sem filtro (`src/pastas.ts:89`); ocultar não mexe nas pastas nem avisa (`src/mensagens.ts:522-545`).
- **Efeito no desktop:** *Atrapalha (pouco).* O número da pasta não bate com a lista.
- **Contorno no cliente:** mostrar a quantidade contada na lista carregada, não o `mensagens` do servidor.
- **Pedido ao servidor:** as quatro propostas do Android.

### S32 · Pastas: WS 67 sem o que mudou e com ids não conferidos

- **Origem:** Android S32 (`ac710eb`). **Estado:** Aberta.
- **Evidência:** `src/pastas.ts:71-78` (`avisar`); em "tirar", o evento repete o corpo como veio (`:165-176`, `mensagens: corpo.mensagens`).
- **Efeito no desktop:** *Atrapalha.* Aplicar o delta pode marcar bolhas erradas.
- **Contorno no cliente:** a cada WS 67, recarregar `GET /pastas` da conversa (e as marcas das bolhas visíveis), sem aplicar o delta.
- **Pedido ao servidor:** `acao` explícita e só os ids que mudaram.

### S33 · `DELETE /pasta/mensagens` com corpo JSON

- **Origem:** Android S33 (`ac710eb`). **Estado:** Aberta.
- **Evidência:** `src/rotas.ts:224`, esquema `src/esquemas.ts:143`.
- **Efeito no desktop:** *Indiferente.* O `reqwest` manda corpo em `DELETE`; só um *proxy* no caminho poderia descartá-lo.
- **Pedido ao servidor:** `POST /pasta/mensagens/tirar` (mantendo a rota atual por um tempo).

### S34 · WS 66 sai antes de a conta estar gravada

- **Origem:** Android S34 (`ac710eb`). **Estado:** Aberta.
- **Evidência:** `notificarContatos()` dentro de `criarConta` (`src/usuarios.ts:111-123`, `:121`), que no `PUT /usuario/novo` roda dentro da transação (`:129-158`); evento sem nenhum dado (`src/websocket.ts:219-224`).
- **Efeito no desktop:** *Atrapalha (pouco).* A conta nova pode não aparecer (ou aparecer sem avatar) na recarga.
- **Contorno no cliente:** ao receber o 66, recarregar `GET /usuario/contatos` com um pequeno atraso (~1 s) e de novo ao abrir a busca. 🆕 No desktop (2.28, registro `2026-11-13-12`): na hora e de novo 1 s depois, uma vez só por rajada; a busca já relê a lista do banco, que essas leituras mantêm.
- **Pedido ao servidor:** mandar depois do commit, com `usuario_id` e a ação.

### S35 · Migração 054: `usuarios` virou `permissoes` sem aviso

- **Origem:** Android S35 (`ac710eb`). **Estado:** Aberta (é histórico de migração).
- **Evidência:** `migracoes/054.sql:1-12`.
- **Efeito no desktop:** *Indiferente* (não usar o código `usuarios`).
- **Pedido ao servidor:** registrar no CHANGELOG e nas notas da versão.

### S36 · Localização: mapa, endereço e rota dependem de serviços públicos 🔒

- **Origem:** Android S36 (`ac710eb`). **Estado:** Aberta.
- **Evidência:** o web chama `tile.openstreetmap.org`, `nominatim.openstreetmap.org` e `router.project-osrm.org` direto (`src/services/mapas.ts:4-9` do web); `GET /recursos` não diz nada sobre mapas (`src/parametros.ts:42-44`).
- **Efeito no desktop:** *Atrapalha.* Para mostrar a localização, o desktop teria de chamar os mesmos serviços: coordenadas e IP vão a terceiros; as regras do OSM pedem `User-Agent` identificável e no máximo 1 busca por segundo no Nominatim; numa rede fechada não há mapa.
- **Contorno no cliente:** mostrar a localização sem mapa por padrão (coordenadas, nome e "Abrir no navegador"); se houver mapa, `User-Agent` próprio, cache de tiles e no máximo 1 busca/s.
- **Pedido ao servidor:** endereços de tiles, geocodificador e roteador nos parâmetros, expostos em `/recursos`; opcionalmente um *proxy* com cache.

### S37 · Localização: validação recusa `null` e não diz o campo

- **Origem:** Android S37 (`ac710eb`). **Estado:** Aberta.
- **Evidência:** `src/mensagens.ts:244-261`, `:349-351` (uma mensagem só, `Localização inválida!`).
- **Efeito no desktop:** *Atrapalha (pouco).*
- **Contorno no cliente:** omitir os opcionais em vez de mandar `null` (`#[serde(skip_serializing_if = "Option::is_none")]`); validar a rota e os números na entrada.
- **Pedido ao servidor:** `null` como ausente, campo na mensagem, conferir a polyline.

### S38 · Espaço usado conta uploads não concluídos

- **Origem:** Android S38 (`ac710eb`). **Estado:** Aberta.
- **Evidência:** `src/anexos.ts:37-53` não filtra `upload_status`.
- **Efeito no desktop:** *Indiferente* (número um pouco maior).
- **Pedido ao servidor:** filtrar `upload_status = 1`.

### S39 · Testes de IA mandam o token salvo ao endereço digitado 🔒

- **Origem:** Android S39 (`ac710eb`). **Estado:** Aberta.
- **Evidência:** `src/parametros.ts:117-132` (`testarEmbeddings`) e `:134-148` (`testarIa`).
- **Efeito no desktop:** *Indiferente* para o cliente; prioridade alta pelo servidor.
- **Pedido ao servidor:** só usar o token salvo com o mesmo endereço salvo.

### S40 · Ramal SIP pelo administrador 🔒

- **Origem:** Android S40 (`be17b8e`). **Estado:** Aberta.
- **Evidência:**
  - sem evento ao dono (`src/sip.ts` não usa o WebSocket);
  - senha salva mantida quando o servidor do ramal muda (`src/sip.ts:94-103`);
  - senhas em texto puro na auditoria (`migracoes/013.sql:50`, `:62`; gatilhos em `migracoes/016.sql`);
  - regex de `ws_server` sem âncora (`src/sip.ts:74`).
- **Efeito no desktop:** *Atrapalha* (item 1), se o desktop tiver telefonia: o ramal muda sem aviso.
- **Contorno no cliente:** reler `GET /sip` ao abrir, ao reconectar e quando o PABX recusar o registro; só registrar com `wss://`.
- **Pedido ao servidor:** as quatro propostas do Android.

### S41 · TURN por UDP anunciado sempre, sem como desligar

- **Origem:** Android S41 (`383eaaa`). **Estado:** Aberta.
- **Evidência:** `turn:<host>:3478?transport=udp` sempre primeiro (`src/chamadas.ts:651-654`); `3478/udp` publicado (`docker-compose.yml:104-105`); os requisitos do `SETUP.md:53` só citam o TCP (o `:102` recomenda liberar o UDP).
- **Efeito no desktop:** *Atrapalha.* Onde o UDP não passa, quem espera a coleta inteira de ICE espera até o limite em cada publicação e assinatura (o Android mediu 5,3 s com o UDP primeiro contra 0,1 s só com TCP; o web continua esperando 5 s, `src/stores/call.ts:255-266` do web).
- **Contorno no cliente:** como o Android (`EsperaColeta`, `19ae919`): mandar a oferta WHIP/WHEP ~1 s depois do primeiro candidato *relay*, sem esperar o fim da coleta; ler `urls` como texto ou lista; pedir `/ice` a cada chamada (credencial de 1 h, `src/chamadas.ts:655`).
- **Pedido ao servidor:** variável ou parâmetro para anunciar ou não o UDP; a 3478/UDP nos requisitos do `SETUP.md`.

### S42 · Sugestão de pasta pela IA: ignoradas só no cliente, sem limite

- **Origem:** Android S42 (`b104db8`). **Estado:** Aberta.
- **Evidência:** `ignorar` vem do cliente (`src/esquemas.ts:172`); pedido em andamento devolvido sem olhar o `ignorar` novo (`src/sugestoesPastas.ts:90-94`); grupo cai em "Crie uma pasta…" (`:96-99`); consulta sem revisão (`:118-124`).
- **Efeito no desktop:** *Atrapalha.* O que foi dispensado no web volta no desktop (e vice-versa).
- **Contorno no cliente:** guardar as dispensadas localmente por pessoa e conversa; filtrar pelas pastas atuais; não repetir o `POST` para "atualizar"; só oferecer na conversa direta.
- **Pedido ao servidor:** as cinco propostas do Android.

### S43 · Eventos para as **outras** conexões do próprio usuário (FMX S17)

- **Origem:** FMX S17. **Estado:** Parcial — vários eventos novos de outubro já chegam também ao próprio usuário; os do núcleo (mensagem, leitura, reação, fixar/arquivar) não.
- **Problema:** o desktop fica aberto o dia todo, e o que o usuário faz em outro aparelho não chega a ele.
- **Evidência:**
  - **Não chegam às outras conexões do próprio usuário:**
    - WS 3 de visualizar/reproduzir/ocultar exclui quem fez (`src/notificacoes.ts:43-49`; `src/mensagens.ts:979-994`, `:543`);
    - WS 2 exclui o remetente (`src/notificacoes.ts:65-66`);
    - WS 7 da reação exclui quem reagiu (`src/mensagens.ts:1200-1204`);
    - WS 8 da confirmação exclui quem confirmou (`:1114-1118`);
    - fixar e arquivar não geram evento (`src/conversas.ts:214-233`);
    - o WS 40 de `PATCH /conversa` exclui quem alterou (`:70`);
    - apagar uma agendada não avisa ninguém (`src/mensagens.ts:547-557`).
  - **Já chegam ao próprio:**
    - WS 61 (atividades; por exemplo, ler uma menção no celular, `src/atividades.ts:148-158`);
    - WS 62 (enquete);
    - WS 65 (`src/mensagens.ts:1158-1161`);
    - WS 67 (pastas, `src/pastas.ts:71-78`);
    - WS 60 (o próprio estado, `src/websocket.ts:404-407`);
    - WS 53/54 a si mesmo na chamada (`src/chamadas.ts:196-197`, `:211-212`).
- **Efeito no desktop:** *Atrapalha (forte).*
  - Ler no celular não apaga a notificação local nem o contador do desktop.
  - Uma mensagem enviada pelo celular não aparece na conversa aberta no desktop até outro evento.
  - Fixar ou arquivar no web não muda o desktop até recarregar `/conversas`.
- **Contorno no cliente:**
  - recarregar `GET /conversas` a cada WS 2/3/40/61, ao focar a janela e a cada ~2 min com a janela visível;
  - ao recarregar, apagar as notificações locais das conversas que ficaram sem não lidas;
  - com uma conversa aberta e a janela visível, um `GET /mensagens` incremental ao focar a janela;
  - um único WebSocket por instância (§2.2, item 1).
- **Pedido ao servidor:**
  - WS 3 também às **outras** conexões de quem marcou;
  - WS 2/WS 7/WS 8 também às outras conexões do remetente;
  - um evento de "conversa alterada para mim" (pode ser o 40) ao fixar, arquivar e mudar a conversa.
  - Os clientes já recarregam por esses eventos.

### S44 · Recusa automática por um aparelho só (FMX S19)

- **Origem:** FMX S19. **Estado:** Aberta.
- **Problema:** cada cliente que toca tem o próprio temporizador (o web, 30 s, `src/stores/call.ts:1928-1932` do web) e, ao vencer, chama `POST /chamada/recusar {nao_atendeu:true}`. O primeiro a vencer marca o participante como "recusou" e manda WS 53 a si mesmo, e todos os aparelhos param de tocar.
- **Evidência:** `src/chamadas.ts:164-199` (status 2 em `:169`, WS 53 a si mesmo em `:196-197`). O `POST /chamada/chamar-novamente` (`b8ea0c2`, `:317-347`) deixa quem liga tocar de novo, mas não evita a recusa.
- **Efeito no desktop:** *Atrapalha.* Um desktop sem ninguém na frente "recusa" por todos os aparelhos depois de 30 s, mesmo que o celular ainda pudesse ser atendido.
- **Contorno no cliente:**
  - temporizador do desktop **maior** que o dos outros clientes (ex.: 45 s), para o celular e o web decidirem primeiro (e o WS 53 a si mesmo parar o desktop);
  - com o usuário longe (sessão bloqueada ou parado há mais de 10 min), parar de tocar sem recusar. Se quem ligou cancelar, o servidor já registra a chamada perdida de quem ficou pendente (`src/chamadas.ts:131-153`).
- **Pedido ao servidor:** a recusa por tempo de um aparelho não encerra o toque dos outros enquanto algum ainda toca; ou o servidor controla o tempo de toque e marca "perdida" uma vez.

### S45 · Validar o identificador nos conteúdos de anexo (FMX S20) 🔒

- **Origem:** FMX S20. **Estado:** Aberta.
- **Problema:** o `conteudo` dos tipos 2/3/4/5 (o SHA-256 do anexo) é aceito como qualquer texto, e o próprio `PUT /anexo` aceita qualquer `identificador`.
- **Evidência:**
  - `PUT /mensagem` só valida o formato da figurinha (`src/mensagens.ts:343-347`) e da localização (`:349-351`); o esquema é `conteudo: string | null` (`src/esquemas.ts:76`);
  - `identificador` sem formato em `src/esquemas.ts:104-108`;
  - o identificador entra no nome do objeto do MinIO (`src/anexos.ts:111`, `conversa/<data>/<identificador>`).
- **Efeito no desktop:** *Atrapalha.* Um cliente malicioso manda `conteudo = ..\..\<caminho>`; um cliente que use o identificador como nome de arquivo no cache cria arquivos fora dele (o FMX antigo fazia isso, doc 04 #26).
- **Contorno no cliente** (defesa em profundidade, mesmo depois da correção):
  - aceitar só `^[0-9a-f]{64}$` como identificador antes de usá-lo em caminho, cache ou URL;
  - conferir o SHA-256 do arquivo baixado contra o identificador;
  - nunca montar caminho com o `nome` vindo do servidor sem sanitizar.
- **Pedido ao servidor:** exigir o formato (`pattern` no esquema de `PUT /anexo`, `GET /anexo*` e nos conteúdos 2–5) e que o anexo exista e esteja concluído no `PUT /mensagem`.

### S46 · Opções explícitas de *keepalive* do WebSocket (FMX S21)

- **Origem:** FMX S21. **Estado:** Aberta.
- **Evidência:**
  - `new Elysia(...).ws('/ws/', { message, close })` sem `idleTimeout` nem `sendPings` (`src/websocket.ts:84-85`): valem os padrões do Bun;
  - a imagem é `oven/bun:1-alpine`, sem versão fixa (`Dockerfile:4`), e o `node_modules` do repositório está vazio: **não dá para confirmar os padrões no código**;
  - o nginx mantém `/ws/` por 3600 s sem tráfego (`bin/nginx/nginx.conf:109-114`).
- **Efeito no desktop:** *Indiferente.* O `tungstenite`/`tokio-tungstenite` responde *pong* a *ping* de carga vazia sozinho (o problema do FMX era o cliente Bird próprio).
- **Contorno no cliente:**
  - *ping* de protocolo próprio a cada 30 s e reconexão se não vier *pong* em ~10 s;
  - espera crescente na reconexão, como o web: `min(30 s, 1 s × 2^n)`;
  - testar uma conexão ociosa por mais de 2 min no servidor de desenvolvimento.
- **Pedido ao servidor:** declarar `idleTimeout` e `sendPings` no código e documentar no contrato; opcionalmente fixar a versão do Bun.

### S47 · WS 2 uma vez por conexão (FMX S22)

- **Origem:** FMX S22 (relacionada à S3). **Estado:** Aberta.
- **Problema:** quem tem N aparelhos com `token_fcm` recebe **N cópias do WS 2 em cada conexão**.
- **Evidência:** a consulta traz uma linha por par usuário × `token_fcm` (`src/notificacoes.ts:56-66`), e o laço chama `notificarNovaMensagem` em cada linha (`:68-69`). O dispositivo do desktop, sem `token_fcm`, não acrescenta cópias, mas recebe as do celular e do web.
- **Efeito no desktop:** *Atrapalha.* Buscas repetidas; som e notificação podem repetir.
- **Contorno no cliente:** o agrupamento da S3 (um `GET /mensagens/novas` por rajada de WS 2) e a notificação local chaveada por `mensagem_id`.
- **Pedido ao servidor:** separar o laço do evento (por usuário distinto) do laço do push (por dispositivo); incluir `conversa_id`/`mensagem_id` (S3).

### S48 · Uma publicação por usuário em cada chamada (FMX S23)

- **Origem:** FMX S23. **Estado:** Aberta, e **agravada pelo web `d244fc8`** (2026-10-18).
- **Problema:** o caminho de mídia é por usuário, `call-<chamada>-u-<usuario>`, e o MediaMTX usa o padrão `overridePublisher: yes` (não sobrescrito). Um segundo aparelho do mesmo usuário que publique no mesmo caminho **derruba a publicação** do primeiro.
- **Evidência:**
  - `bin/mediamtx/mediamtx.docker.yml:27-38` (sem `overridePublisher`);
  - `POST /chamada/entrar` repetido por outro aparelho não é recusado (`src/chamadas.ts:201-214`; o `entrou_em is null` só evita regravar a data, mas o evento e os avisos saem);
  - **o web publica enquanto toca:** `prepararRecebimento` chama `publicarLocalNaSala` antes de atender (`src/stores/call.ts:743-783` do web, "Stream local publicado enquanto toca"). Duas abas ou aparelhos tocando ao mesmo tempo disputam o caminho, até o WS 54 a si mesmo fazer a que não atendeu parar (`src/stores/call.ts:1980-1987` do web).
- **Efeito no desktop:** *Atrapalha.* Se o desktop e o web do mesmo usuário tocam juntos, a publicação de quem atendeu pode ser derrubada por quem ainda está tocando (corrida curta, mas com áudio cortado no início).
- **Contorno no cliente:**
  - só publicar **depois** do `POST /chamada/entrar` deste aparelho, ou, se o desktop pré-conectar como o web, só **assinar** os outros enquanto toca;
  - ao receber WS 54 com `usuario_id` = o próprio, enquanto toca: "atendida em outro aparelho", parar de tocar e não publicar;
  - nunca publicar duas vezes da mesma instância.
- **Pedido ao servidor:** documentar no contrato que só um aparelho do usuário publica por chamada; recusar `/chamada/entrar` repetido do mesmo usuário enquanto ele estiver "Entrou" em outro aparelho, ou incluir o dispositivo no caminho (com a autenticação da S4, o token de chamada pode carregar o dispositivo).

### S49 · Onde o desktop descobre a versão nova (FMX S24)

- **Origem:** FMX S24 (relacionada à S10). **Estado:** Aberta.
- **Evidência:** nada no servidor expõe a versão do cliente desktop: `/recursos` não tem versão (`src/parametros.ts:42-44`), e o nginx de produção só serve a página (`bin/nginx/producao/pagina.conf`).
- **Efeito no desktop:** *Indiferente* para começar.
- **Contorno no cliente:** atualização pelas *releases* do GitHub do próprio repositório, como o Android faz com a versão de teste (`publicar.ps1`, *pre-release*), com instalador assinado e *hash* conferido; um arquivo por plataforma (Windows agora; Linux/macOS depois).
- **Pedido ao servidor** (só se a instalação precisar de controle próprio): um arquivo estático no nginx (ex.: `/downloads/<plataforma>/versao.json` com versão, URL e *hash*) ou um campo em `/recursos`; e a versão mínima aceita da API (S10/S12).

### S50 · O `PUT /mensagem` sem chave de idempotência 🆕

- **Origem:** desktop, na 3.9 (2026-11-13; registro `2026-11-13-30`). **Estado:** Aberta em `331083b`.
- **Evidência:** o corpo do `PUT /mensagem` (`src/esquemas.ts:72`, `incluirMensagem`) não traz um identificador do cliente, e o `incluirMensagem` (`src/mensagens.ts:312`, pela rota em `src/rotas.ts:125`) grava sempre uma mensagem nova.
- **Efeito no desktop:** *Atrapalha*, num caso raro. Quando a resposta se perde depois de o servidor gravar (o prazo esgota, ou a conexão cai no meio da resposta), a fila não sabe se a mensagem chegou. Ela tenta de novo, e a mensagem sai duas vezes. O Kotlin tem o mesmo caso.
- **Contorno no cliente:** a fila repete o que não chegou ao servidor e o que ele recusou com 5xx ou 429. A resposta ilegível não repete: a mensagem fica "Não enviada", com o "Reenviar". O prazo esgotado e a conexão caída no meio continuam repetindo, porque não dá para separá-los do "não chegou".
- **Pedido ao servidor:** um campo opcional no `PUT /mensagem` com um identificador do cliente (UUID), único por usuário. Com um repetido, o servidor devolve a mensagem já gravada em vez de gravar outra.

### S51 · O anexo pendente ou que falhou não ganha outra URL de envio 🆕

- **Origem:** desktop, na 4.2 (2026-11-14; registro `2026-11-14-06`). Detalha a pegadinha 38 do doc 01. **Estado:** Aberta em `331083b`.
- **Evidência:**
  - `src/anexos.ts:104-106`: com o identificador já gravado, o `PUT /anexo` devolve `existe: true`, o `id` em texto e a URL de **leitura** (`GET`, 600 s), qualquer que seja o `upload_status`. A URL de envio (`PUT`, 300 s) só sai para o novo (`:121`);
  - a tarefa `verificarAnexosPendentes` (`src/tarefas.ts:47-66`) marca como falhou (2) o pendente sem o objeto depois de `TIMEOUT_UPLOAD_MINUTOS`;
  - o `confirmarUpload` (`src/anexos.ts:124-136`) recusa com 400 o que não tem o objeto.
- **Efeito no desktop:** *Atrapalha.* O envio que caiu no meio (a rede, o app fechado, o 403 do MinIO com a URL vencida) deixa o anexo pendente e sem o objeto. O identificador é o SHA-256 do conteúdo, então o mesmo arquivo cai sempre no mesmo registro: fora da sessão que guardou a URL de envio, ninguém consegue subi-lo de novo. O pendente espera a tarefa marcá-lo como falhou, e o que falhou fica para sempre sem o arquivo. A mensagem com esse arquivo não sai, e o mesmo arquivo não serve mais como imagem do grupo.
- **Contorno no cliente** (4.2, `AnexosRepositorio`):
  - a URL de envio fica guardada na sessão por 270 s, e o pendente recomeça por ela (a rede que caiu no meio);
  - antes de desistir, o `POST /anexo/confirmar`, porque o objeto pode ter chegado (o envio do web, que não confirma, W3);
  - sem a URL, a fila conta a tentativa (o pendente) ou desiste na hora (o que falhou), e a mensagem fica "Não enviada", com o "Reenviar". Na imagem do grupo, o motivo aparece: "O envio do arquivo não terminou no servidor. Tente de novo mais tarde." ou "O servidor não aceita mais este arquivo. Escolha outro.";
  - o servidor falso dos testes (`AnexosFalsos::renovar_a_url`) já responde como o pedido abaixo, e o cliente sobe pela URL nova sem mudança.
- **Pedido ao servidor:** no `PUT /anexo` de um identificador com `upload_status` ≠ 1 e sem o objeto no MinIO, devolver `existe: false`, o mesmo `id` e uma URL de envio nova (com o status de volta a 0). No `existe: true`, mandar também o `upload_status` e o `id` como número.

### S52 · O conteúdo da imagem sem o tamanho dela 🆕

- **Origem:** desktop, na 4.7 (2026-11-15; registro `2026-11-15-01`). **Estado:** Aberta em `db5616d`.
- **Evidência:** o conteúdo da mensagem é só `{ordem, tipo, conteudo}` (`src/esquemas.ts:76`, `incluirMensagem`), e o `conteudo` da imagem é o identificador do anexo. Nem a mensagem nem o `GET /anexo` dizem a largura e a altura da imagem.
- **Efeito no desktop:** *Atrapalha.* A bolha só sabe o tamanho da imagem depois do download. Até lá, ela fica com 224 × 160 (o `min-w`/`min-h` do web, `MessageContent.vue:117`), e a lista pula quando a imagem chega e a bolha muda de altura. Na conversa aberta no meio do histórico, cada imagem que chega mexe na posição. O web tem o mesmo pulo (o tamanho mínimo até a imagem carregar).
- **Contorno no cliente:** o tamanho de "carregando" do web; a miniatura gerada no app guarda o tamanho original, e a bolha usa a proporção dele quando volta à tela (sem outro download, pelo cache da 4.5).
- **Pedido ao servidor:** guardar a largura e a altura da imagem no anexo (o cliente manda no `PUT /anexo`, ou o servidor lê do objeto) e devolvê-las com a mensagem (no conteúdo, ou num campo do anexo que vem junto), para a bolha reservar o espaço antes do download.

### S55 · O "gravando áudio" não tem o "parou" 🆕

- **Origem:** desktop, na 4.9 (2026-11-15; registro `2026-11-15-12`). **Estado:** Aberta em `db5616d`.
- **Evidência:** o `POST /conversa/gravando` (`src/rotas.ts:118`) só chama o `avisarAtividade` (`src/conversas.ts:269-272`), que manda o WS 5 `{tipo, conversa_id, usuario_id}` aos outros membros. Não há rota nem tipo para "parei de gravar". O web (`361716d`) repete o aviso a cada 2,5 s e quem recebe apaga o "gravando" depois de 4 s sem aviso (`GRAVANDO_EXPIRACAO_MS`, `src/stores/chat.ts:71`; `tratarGravando`, `:1238`). O "digitando" (WS 4) é igual.
- **Efeito no desktop:** *Indiferente* (cosmético). Depois do "Enviar áudio" ou do "Descartar", os outros membros continuam vendo "gravando áudio" por até 4 s. O áudio pode chegar enquanto o aviso ainda está na tela, e o descartado parece um áudio que não veio.
- **Contorno no cliente:** o desktop avisa na hora em que a barra abre e a cada 2,5 s enquanto ela fica aberta (gravando ou pausada, como o web) e para de avisar no envio, no descarte e ao fechar o chat. Quem recebe expira pelo tempo, como o web.
- **Pedido ao servidor:** um "parou" (o mesmo `POST /conversa/gravando` com `{ "id", "gravando": false }`, repassado como WS 5 com `ativo: false`, ou um tipo novo), para quem recebe apagar o aviso na hora. Vale também para o "digitando".

### S56 · O vídeo sem a prévia, o tamanho e a duração 🆕

- **Origem:** desktop, na 4.11 (2026-11-15; registro `2026-11-15-15`). **Estado:** Aberta em `db5616d`.
- **Evidência:** o vídeo vai como arquivo (tipo 3, com a extensão `mp4`/`webm`/`mov`), e o conteúdo é só o identificador. O `PUT /anexo` guarda a duração e a onda só do áudio (tipos 4 e 5, `src/anexos.ts:85-95`, a `anexo_audio`; `src/esquemas.ts:109-111`). Do vídeo, nem a mensagem nem o `GET /anexo` dizem a largura, a altura, a duração ou um quadro de prévia.
- **Efeito no desktop:** *Atrapalha.* O web mostra o primeiro quadro pelo `<video src="url#t=0.1" preload="metadata">` (`MessageContent.vue:304-308`, `PlayerVideo.vue`), que lê só o começo do arquivo pela URL assinada. O desktop baixa o vídeo **inteiro** para o cache (o download da 4.5, com o SHA-256 conferido) antes de tirar o primeiro quadro: um vídeo de 50 MB baixa todo só para a bolha, e a bolha fica com o tamanho de "carregando" até lá (o mesmo pulo da S52).
- **Contorno no cliente:** o vídeo baixa uma vez para o cache (a mesma cópia toca no visualizador e abre no programa do sistema, sem outro download), e o primeiro quadro fica na memória com o tamanho do vídeo, como a miniatura da imagem.
- **Pedido ao servidor:** guardar no anexo de vídeo a largura, a altura e a duração (o cliente manda no `PUT /anexo`, como a duração do áudio) e, de preferência, um quadro de prévia pequeno (um JPEG ao lado do objeto, com a URL no `GET /anexo`), e devolvê-los com a mensagem. Assim a bolha reserva o espaço, mostra o tempo e só baixa o vídeo quando a pessoa toca.

### S57 · Sem o "silenciar a conversa" (o mudo por conversa) 🆕

- **Origem:** desktop, na 5.2 (2026-11-15; registro `2026-11-15-21`). **Estado:** Aberta em `db5616d`.
- **Evidência:** o servidor guarda por pessoa só o arquivar (`conversa_usuario.arquivada_em`, `migracoes/029.sql:4`, com o `PATCH /conversa/arquivada`); não há coluna nem rota de "silenciada". O web também não tem mudo nenhum: o `playNotificationSound` (`src/utils/sound.ts`) toca a cada lote de outra pessoa fora da conversa aberta e focada (`src/stores/chat.ts:1043-1052`), e o Kotlin (`reescrita`) não tem a opção.
- **Efeito no desktop:** *Atrapalha.* O DSK-06 pede o mudo geral e o por conversa. O geral é do computador (a preferência `sons_mudos`, 5.2). O por conversa, guardado só no desktop, não valeria no web nem no celular da mesma conta, e sairia com o "Sair da conta".
- **Contorno no cliente:** só o mudo geral; a conversa que incomoda, a pessoa arquiva (a arquivada não toca, 2.11).
- **Pedido ao servidor:** um `silenciada_em` (ou `silenciada_ate`, para "por 8 horas") em `conversa_usuario`, como o `arquivada_em`, com um `PATCH /conversa/silenciada` e o campo no `GET /conversas`; a conversa silenciada conta nas não lidas, mas não toca nem mostra o toast (o desktop e o web seguem o campo, e o push do Android também).

### S62 · O 53 e o 54 a mim mesmo não dizem de qual aparelho vieram 🆕

- **Origem:** desktop, na 6.10 (2026-11-15; registro `2026-11-15-43`). **Estado:** Aberta em `db5616d`.
- **Problema:** o `POST /chamada/recusar` e o `POST /chamada/entrar` mandam o WS 53 e o WS 54 também a quem recusou ou atendeu, em **todas** as conexões dele, com `{tipo, chamada_id, usuario_id}` e nada mais. O aparelho que recebe o 54 com o meu id não sabe se foi ele mesmo ou outro aparelho da mesma conta.
- **Evidência:** `src/chamadas.ts:195-197` (o 53 aos outros e o `notificarChamada(chamada, usuario, usuario, …)` a si mesmo) e `:210-212` (o mesmo com o 54); o `notificarChamada` manda só `chamada_id` e `usuario_id` (`src/websocket.ts:236-238`), e o `enviar` vai a todas as conexões do usuário (`:167-176`). O `entrar` repetido por outro aparelho não é recusado (S48).
- **Efeito no desktop:** *Atrapalha.* O desktop decide pela fase: o 54 com o meu id **tocando** é "atendida em outro aparelho" (para de tocar, sem REST e sem publicar); em `Conectando` (atendi aqui), é o eco do meu `entrar`. Se a pessoa atender aqui e no celular quase juntos, os dois aparelhos ficam na chamada, e a publicação de um derruba a do outro (S48).
- **Contorno no cliente:** a regra da fase (FC-709, 6.10); o desktop só publica depois do clique em "Atender" (nunca enquanto toca).
- **Pedido ao servidor:** mandar no 53 e no 54 o `dispositivo_id` de quem agiu (o `PATCH /dispositivo` já dá o id ao aparelho) ou o id da conexão; e recusar com 409 o segundo `entrar` do mesmo usuário vindo de outro aparelho enquanto o primeiro está na chamada.

### S64 · O 51 não diz o tipo da chamada nem o nome de quem liga 🆕

- **Origem:** desktop, na 6.7 (2026-11-15; registro `2026-11-15-49`). **Estado:** Aberta em `db5616d`.
- **Problema:** o WS 51 chega só com `{tipo, chamada_id, usuario_id}`. Para a janela da recebida dizer "<nome> está ligando..." e "Vídeo + Áudio" ou "Somente Áudio", o cliente precisa antes do `GET /chamada/dados?id=`: o toque e a janela esperam uma ida ao servidor a cada chamada que chega.
- **Evidência:** `src/chamadas.ts:110` (o `iniciar`), `:311` (o `PUT /chamada/usuario`) e `:340` (o `chamar-novamente`) chamam o `notificarMembrosChamada` ou o `notificarChamada`, que mandam só o `chamada_id` e o `usuario_id` (`src/notificacoes.ts:25-39`, `src/websocket.ts:236-238`).
- **Efeito no desktop:** *Atrapalha.* Com o servidor lento ou a rede ruim, a chamada demora a tocar, e o `GET` que falha deixa a chamada sem tocar até a próxima busca das pendentes (6.11). O web e o Kotlin fazem o mesmo `GET`.
- **Contorno no cliente:** o gerenciador busca os dados e só então toca (o `EstadoChamada::tocando`); a janela abre com eles (6.7).
- **Pedido ao servidor:** mandar no 51 o `tipo` da chamada e o `usuario_nome` de quem ligou (o que a janela mostra), mantendo o `GET /chamada/dados` para os participantes.

### S65 · O período do `GET /chamadas` é em dias UTC 🆕

- **Origem:** desktop, na 6.16 (2026-11-15; registro `2026-11-15-51`). **Estado:** Aberta em `db5616d`.
- **Problema:** o histórico filtra o `de` com `c.criado_em >= de::timestamp` e o `ate` com `c.criado_em < (ate::date + 1)`, e o `criado_em` é UTC. O web e o Kotlin mandam os dias como a pessoa escolheu (`AAAA-MM-DD`): em Brasília (UTC−3), "Até 08/10" deixa de fora as chamadas das 21h às 23h59 do dia 8, e "De 08/10" traz as das 21h do dia 7.
- **Evidência:** `src/chamadas.ts:503-504` (o `historicoChamadas`); o web manda o texto do `DateInput` (`src/components/ChamadaHistorico.vue`, `carregarChamadas`), e o Kotlin, o `LocalDate.toString()`.
- **Efeito no desktop:** *Indiferente*, com o contorno.
- **Contorno no cliente:** o desktop manda o `de` como o começo do dia local já em UTC (`2026-10-08T03:00:00`, que o `::timestamp` aceita) e o `ate` como o dia UTC em que o dia local acaba (`2026-10-09` em UTC−3), e corta na tela o que passa do fim local (`PeriodoDoHistorico::consulta` e `contem`, `conversa-modelo`).
- **Pedido ao servidor:** aceitar o `de` e o `ate` com o fuso (`2026-10-08T00:00:00-03:00`, comparados como `timestamptz`), ou um parâmetro `fuso`; o web e o Kotlin passam a mandar o dia local com ele.

---

## 4. Achados no cliente web (para o repositório `conversa-web`), revalidados em `1dab7dd`

Não afetam o servidor; valem uma *issue* no web. O W5 é novo nesta revalidação; o W6 veio depois, na 2.16 do desktop (2026-11-13).

| # | Achado | Estado em `1dab7dd` | Evidência | Risco | Para o desktop |
|---|---|---|---|---|---|
| W1 | A pesquisa global destaca o termo com `v-html` **sem escapar** o texto da mensagem | **Aberto** (o arquivo não muda desde `4007600`, 2026-09-26) | `src/components/PesquisaAvancada.vue:50`, `:103-108` (`destacarTermo` só escapa o termo para a regex); `src/utils/formatters.ts:43-45`, `:84-90` (`resumirTexto`/`resumoMensagem` não escapam HTML) | XSS armazenado: uma mensagem com HTML roda na pesquisa de quem buscar um termo que ela contém | Na interface Iron, renderizar texto de mensagem sempre como texto, nunca como HTML |
| W2 | O logout não apaga os dados locais da conta | **Aberto e maior:** além dos rascunhos, agora os resumos por IA | `src/services/rascunhos.ts:29` (`conversa-rascunhos`); `src/services/resumosSalvos.ts:13` (`conversa-resumos`, com o texto resumido das conversas); `src/stores/auth.ts:204-212` e `src/App.vue:753-763` não os apagam | Num computador compartilhado, o próximo usuário do navegador fica com rascunhos e resumos do anterior no disco | Ao sair da conta, apagar o banco local da conta (mensagens em cache, rascunhos, resumos, anexos em cache) |
| W3 | O web nunca chama `POST /anexo/confirmar` | **Aberto** | `src/services/conversaApi.ts:199-220` (`uploadAnexo` termina no PUT da URL assinada). Além disso, `:202-206` trata o `existe` do `GET /anexo/existe` como pronto sem olhar `upload_status` (pendente ou falhou) | Funcional: a confirmação fica para a tarefa do servidor ou para o primeiro `GET /anexo`; um anexo que falhou é reaproveitado como se existisse | Chamar o confirmar depois do upload (como recomenda o contrato) e, com `existe` e `upload_status` ≠ 1, refazer o upload. 🆕 Feito na 4.2 (2026-11-14): o desktop confirma depois de cada envio e, com o pendente ou o que falhou, confirma antes de subir de novo. Refazer o upload sem a URL desta sessão depende da S51 |
| W4 | Textos sem acento | **Aberto em parte** (a citação antiga `stores/chat.ts:975` não vale mais) | `src/App.vue:21` ("Conexao em tempo real indisponivel — usando atualizacao periodica"); `src/components/UserInfoModal.vue:31`, `:35` ("Nao informado"); `src/components/ProfileSettingsModal.vue:17` ("Configuracoes"), `:541-542` ("Gravacao de audio", "Camera", "Chamadas de video") | Cosmético | Usar a forma acentuada |
| W6 🆕 | A presença (tipo 63) vai logo depois do login do socket, sem esperar o servidor aceitar o login | **Aberto** (achado em 2026-11-13, na 2.16 do desktop; registro `2026-11-13-04`) | Web: `src/stores/chat.ts:817-831` (o `onopen` manda o login e, em seguida, o `enviarPresenca()`, que guarda o texto em `ultimaPresenca` e não repete). Servidor (`331083b`): `src/websocket.ts:127` espera o `verificarToken`; nesse meio-tempo, o 63 não acha o usuário da conexão e não faz nada (`:100-110`); depois, o login põe `{ativo: true, conversa: null}` (`:134`) | Depois de cada (re)conexão, a aba pode ficar "ativa, sem conversa" para os outros até a próxima mudança (o "nesta conversa" some, e a aba escondida ou parada aparece ativa) | O desktop manda o 63 só depois do **meu WS 60** naquela conexão, como o Kotlin (`PresencaRepositorio.logado`) |
| W5 | O logout não limpa o `token_fcm` do dispositivo | **Novo** | `src/stores/auth.ts:131-136` grava o token pelo `PATCH /dispositivo`; o logout (`:204-212`) não manda `token_fcm: null` nem apaga o token no Firebase; o *service worker* mostra qualquer push recebido (`public/firebase-messaging-sw.js:17-21`) | Depois de sair, o navegador continua recebendo as notificações (remetente e texto) da conta anterior sempre que ela não tiver socket aberto. O doc 01 §7.3 já diz que o "logout" é `token_fcm: null` | Sem efeito (o desktop não usa FCM). Reforça o pedido de `POST /logout` no servidor (§2.3) |

---

## 5. Ordem sugerida no servidor (visão do desktop)

| Ordem | Itens | Por quê |
|---|---|---|
| 1 | **S2 + S18** | Sem isso, o desktop conectado deixa o celular sem push; define como o desktop se conecta (§2) |
| 2 | **S13** | O desktop fica aberto mais de 12 h todo dia; sem renovação, pede login diariamente (guardar a senha é proibido) |
| 3 | 🔒 S4 (MediaMTX e `GET /anexo`), S45, S22, S28 (itens 1, 5 e 8), S29, S39, S40 (itens 2 e 3), S36 | Privacidade e segurança: tela compartilhada e chamadas assistíveis, anexos alheios, presença falsa, permissões dribladas, rede interna, tokens e senhas |
| 4 | S43, S44, S47, S48, S3 | Coerência entre os aparelhos do mesmo usuário, que pesa mais num cliente sempre aberto |
| 5 | S7, S8, S9, S11, S12, S14, S17, S41, S27, S46, S50, S51 | Robustez para todos os clientes |
| 6 | S1, S5, S6, S10, S15, S16, S19, S20, S21, S25, S26, S30, S31, S32, S33, S34, S35, S37, S38, S40 (itens 1 e 4), S42, S49, S52, S55, S56, S57, S64 | Higiene e evolução |
| — | S23, S24 | Só do Android, em espera |

---

## 6. Dúvidas em aberto

1. **Padrões do Bun no WebSocket (S46).** Não dá para confirmar `idleTimeout`/`sendPings` pelo código (o `node_modules` está vazio e a imagem `oven/bun:1-alpine` não fixa a versão). Medir com o servidor de desenvolvimento.
2. **Credencial TURN de 1 h em chamadas longas.** O `username` vence em 3600 s (`src/chamadas.ts:655`). Não está confirmado se o coturn (`use-auth-secret`) recusa a renovação da alocação depois que o carimbo vence. Se recusar, uma chamada ou um compartilhamento de tela de mais de ~1 h cai. Testar antes de a chamada do desktop ficar pronta.
3. **Decisões D11 e D13 do FMX valem para o cliente Rust?** (D11: não guardar a senha; D13: fechar o socket ao bloquear, suspender e com 10 min parado.) O §2.2 supõe que sim: guarda só o token, no cofre do sistema, e pede login quando ele vence.
4. **Os documentos antigos do FMX citam S17–S24 no sentido antigo** (`docs/auditoria-2026-10/08`, `01` pegadinha 51, `TODO.md`), e o doc 08 do Android não recebeu as pendências novas do FMX (o FMX previa isso na etapa 0.6). Este documento não altera nenhum deles: atualizar as referências e levar S43–S49 para o Android fica a decidir.
5. **Mapa no desktop (S36):** a localização vai ter mapa no desktop? Se sim, a chamada direta aos serviços do OSM precisa de `User-Agent` próprio e de cache, e a privacidade fica igual à do web.

---

## 7. Histórico deste documento

| Data | Servidor / web | O que mudou |
|---|---|---|
| 2026-11-08 | `331083b` / `1dab7dd` | Versão inicial para o cliente desktop em Rust + Iron.<br>Juntou o doc 08 do FMX (2026-10-08, servidor `779c8ed`) com o doc 08 do Android (notas até 2026-10-27, servidor `331083b`) numa numeração estável: S1–S42 do Android e o mapa FMX S17–S24 → S43, S18, S44–S49.<br>Revalidação de todas as pendências e de W1–W4, com arquivo:linha. Nenhuma fechou por completo.<br>Achados desta revalidação: o socket não reconfere o token vencido (agrava S2/S13); o `331083b` obriga a mandar `conversa_id: null` ao esconder a janela (S18, S22); `compartilhar_tela` não é conferida no servidor (S28); o web publica enquanto toca (`d244fc8`, agrava S48); o identificador entra no nome do objeto do MinIO (S45); o W2 passou a incluir os resumos; e o W5 é novo |
| 2026-11-13 | `331083b` / `1dab7dd` | W6 (novo, na 2.16 do desktop): o web manda a presença logo depois do login do socket, e o servidor descarta o 63 que chega enquanto confere o token. Registro `2026-11-13-04` |
| 2026-11-14 | `331083b` / `1dab7dd` | S51 (nova, na 4.2 do desktop): o anexo pendente ou que falhou não ganha outra URL de envio. W3: o desktop já confirma. Registro `2026-11-14-06` |
| 2026-11-15 | `db5616d` / — | S52 (nova, na 4.7 do desktop): o conteúdo da imagem sem o tamanho dela. Registro `2026-11-15-01` |
| 2026-11-15 | `db5616d` / `361716d` | S55 (nova, na 4.9 do desktop): o "gravando áudio" não tem o "parou". Registro `2026-11-15-12` |
| 2026-11-15 | `db5616d` / — | S56 (nova, na 4.11 do desktop): o vídeo sem a prévia, o tamanho e a duração; o desktop baixa o vídeo inteiro para o primeiro quadro. Registro `2026-11-15-15` |
| 2026-11-15 | `db5616d` / `361716d` | S57 (nova, na 5.2 do desktop): sem o "silenciar a conversa"; o web também não tem mudo. Registro `2026-11-15-21` |
| 2026-11-15 | `db5616d` / `361716d` | A S57 entrou na ordem sugerida (§5, ordem 6, com a S55 e a S56). Registro `2026-11-15-34` |
| 2026-11-15 | `db5616d` / — | A S50 entrou na ordem sugerida (§5, ordem 5, com a S51: a mensagem que sai duas vezes quando a resposta se perde é robustez, como o anexo que não ganha outra URL). Registro `2026-11-15-39` |
| 2026-11-15 | `db5616d` / `361716d` | S64 (nova, na 6.7 do desktop): o 51 não diz o tipo da chamada nem o nome de quem liga; a janela da recebida espera o `GET /chamada/dados`. Entrou na ordem sugerida (§5, ordem 6). Registro `2026-11-15-49` |
