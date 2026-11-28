# 02 — O que mudou no servidor e no web desde a auditoria do FMX

**Data:** 2026-11-08 · **Intervalo:** servidor `779c8ed` → `331083b` (13 commits, 2026-10-09 a 2026-10-22) e web `e8d82cb` → `1dab7dd` (20 commits, 2026-10-09 a 2026-10-27).
**Método:**
- leitura dos commits nos dois repositórios (`git log 779c8ed..331083b`, `git log e8d82cb..1dab7dd`);
- os registros de sincronização do Android (`conversa-android-kotlin/docs/historico/2026-10-13-01` … `2026-10-27-02`), que já levaram cada mudança ao contrato e ao inventário e foram implementados e testados no app Kotlin;
- o OpenAPI baixado do servidor de desenvolvimento em 2026-11-08: **123 operações** em 96 caminhos, idêntico ao do Android (`docs/contrato/openapi.json`, atualizado nesta auditoria; o anterior tinha 69).

**Para que serve este documento:** a auditoria do FMX (`docs/auditoria-2026-10/`) e a base Delphi (`nova-base`) foram escritas contra o servidor `779c8ed` e o web `e8d82cb`. O app novo em Rust + Iron parte do contrato atual (doc 01) e do inventário atual (doc 03); este documento só mostra **o que ficou velho** nos documentos do FMX e no código Delphi congelado, e o que o app novo tem de fazer certo desde o começo.

> Não há "quebras" a corrigir: o app desktop novo ainda não existe. As quebras que o Android sofreu com essas mudanças (§4) viram requisitos do app novo desde a primeira versão.

---

## 1. Números

| O quê | Auditoria do FMX (2026-10-09) | Agora (2026-11-08) |
|---|---|---|
| Rotas REST (OpenAPI) | 69 | **123** (as 122 do contrato + a documentação) |
| Tipos do WebSocket | 0–7, 40, 51–57, 60–62 | + **8** (confirmação de leitura), **63** (presença, nos dois sentidos), **64** (postagem), **65** (confirmação pedida), **66** (contatos), **67** (pastas) |
| Migrações do banco | até `036.sql` | até **`057.sql`** |
| Funcionalidades do web | 137 | **178** (doc 03) |
| Conteúdos de mensagem | tipos 1–8 | + **9** (localização e trajeto) |
| Serviços no Docker | api, nginx, postgres, minio, mediamtx, coturn | + **qdrant** (base de conhecimento dos bots); volumes renomeados para `conversa-postgres`/`conversa-minio` |

---

## 2. Servidor (`779c8ed` → `331083b`)

| Commit | Data | O que mudou | O que o desktop tem de fazer |
|---|---|---|---|
| `b8ea0c2` | 10-09 | **Presença** ativo/ausente/offline com "visto por último" (migração 040, WS 60 com estado, WS 63 nos dois sentidos); **confirmação de leitura** (039, WS 8); **resumo da conversa por IA**; imagem/emoji do grupo; **chamar de novo** (`POST /chamada/chamar-novamente`); `GET /recursos` (o que está ligado no servidor) | Mandar o WS 63 com o estado do app e a conversa aberta (ativo quando há uso; ausente com a máquina parada ou bloqueada; §15 do doc 01); mostrar estado e "visto por último"; o "chamar de novo" tem de **tocar** como uma chamada nova (o Android não tocava: FC-724) |
| `ea7e974` | 10-09 | IA pede JSON por `json_schema` | Nada (interno) |
| `ea02f57` | 10-09 | **Sugestão de texto** por IA (`POST /ia/sugestao`) | Sugestão no campo (ENV-24/25) |
| `a40fd47` | 10-10 | O chat da chamada reaproveitava a conversa de origem | Substituído pelo `6d20ff7` |
| `12cf0cf` | 10-11 | **Postagens em grupo** com respostas embaixo (042, WS 64) | As respostas de postagem **não podem prender o contador de não lidas** (quebra P0 do Android: FC-316) |
| `6d20ff7` | 10-13 | Confirmação com **lista e prazo** (`POST /mensagem/pedir-confirmacao`, 043, WS 65); **o chat da ligação volta a ser um grupo novo**; áudio que ganha vídeo vira vídeo; pesquisa nos chats das ligações | Seção "Chamadas (N)" na lista; não descartar os chats das ligações na pesquisa |
| `e25c4db` | 10-14 | Atividade de resposta/menção já lida no chat deixa de contar | Contador de atividades coerente com o chat |
| `ef13c22` | 10-15 | **Bots de IA** (com ferramentas externas e base de conhecimento no Qdrant), **permissões de uso por pessoa conferidas em cada rota** (046, 048, 049), **cadastro aberto/fechado** (`GET /cadastro`) e cadastro pelo administrador, atividades pendentes até concluir (044), **duração e onda do áudio** junto da transcrição (045) | Esconder/desabilitar o que a pessoa não pode (GER-09) e tratar o 403 da rota; login sem "Criar conta" com cadastro fechado; pílula "Bot" e regras de bot (sem ligar, fora da chamada); onda do áudio vinda do servidor |
| `ac710eb` | 10-16 | **Pastas de mensagens** na conversa direta (056, WS 67), **localização e trajeto** (conteúdo tipo 9, 055), **espaço usado** por pessoa (`GET /usuario/espaco`), servidor de embeddings próprio (053), a permissão `usuarios` juntada a `permissoes`, **contatos pelo WS 66** | Bolha de localização (mapa estático/link), pastas, espaço usado nas Configurações; atualizar contatos pelo WS 66 |
| `be17b8e` | 10-18 | **Ramal SIP configurado só pelo administrador** (057); saíram `PUT`/`PATCH /sip` | Aba Voip só leitura; telefonia nas Pessoas (administração) |
| `383eaaa` | 10-18 | **TURN por UDP na 3478**, com o TCP de reserva; o `urls` do `GET /ice` virou **lista** | Ler `urls` como lista (aceitar texto também); não forçar TCP |
| `b104db8` | 10-18 | Sugestão de pasta pela IA (`/pastas/sugerir`, `/pastas/sugestao`) | Painel de sugestões nas pastas |
| `331083b` | 10-22 | A conexão parada continua "nesta conversa": o "nesta conversa" só sai com `conversa_id: null` ou ao fechar | Mandar `conversa_id: null` ao sair da conversa, minimizar para a bandeja ou bloquear a sessão |

🆕 **2026-11-27, sem commit ainda** (no `conversa` e no `conversa-web`, esperando o responsável; registro `2026-11-27-06`): a **S15**. O `DELETE /conversa/usuario` aceita, além do próprio vínculo, o de outra pessoa quando quem pede **criou o grupo** (`conversa.criado_por`, a mesma regra do "dono do grupo" das votações) e ainda está nele; o resto volta 403 "Só quem criou o grupo remove outros participantes.". A saída e a remoção mandam o **WS 40** aos que ficam e a quem foi removido. O `GET /conversa/usuarios` traz `criador` em cada membro. No web, o "Remover" só aparece para quem criou. O desktop: o "Remover" no painel do grupo (CON-08).

Pendências novas do servidor que vieram dessas mudanças (S25–S42 no Android) estão no doc 08 desta pasta, já com a numeração única.

---

## 3. Web (`e8d82cb` → `1dab7dd`)

| Commit | Data | O que mudou |
|---|---|---|
| `769bd7d` | 10-09 | Presença, confirmação de leitura, resumo por IA e ajustes nas chamadas |
| `05507a0` | 10-09 | Resumo da conversa guardado no IndexedDB |
| `f798e9c` | 10-09 | Sugestão de texto |
| `964ed72` | 10-10 | **Chamada de vídeo em aba própria**, chat da ligação expandido, testes e2e |
| `d202c06` | 10-11 | Postagens em grupo, **todos os emojis** no seletor, **figurinhas só do pacote Noto**, pesquisa nova |
| `e33ecba` | 10-13 | Confirmação de leitura com lista, código como peça no campo, postagem na largura do chat, criar grupo com imagem/emoji |
| `8b43965` | 10-14 | **Temas prontos**, balões com cores próprias, seletor de emoji mais rápido |
| `9c6e8a6` | 10-15 | Bots de IA, permissões de uso, cadastro pelo administrador, **visualizador do Office**, player de vídeo na bolha |
| `f351190` | 10-16 | Pastas, localização (mapa Leaflet, busca no Nominatim, rota no OSRM), velocidade do áudio, anexos de todas as conversas, **Configurações em menus com sub-abas** |
| `8385b22` | 10-18 | Telefonia SIP configurada pelo administrador |
| `d244fc8` | 10-18 | **Chamada já conectada enquanto toca** (pré-conexão), **áudios em sequência**, clique direito na seleção |
| `57bd9f0` | 10-18 | Sugestões da IA no painel de pastas |
| `77c7821` | 10-19 | **Câmera no "+"**: foto ou vídeo, com prévia e legenda |
| `3689155` | 10-19 | **Tabelas CSV/TSV** nos blocos de código e tabela colada virando bloco |
| `30035bb` | 10-22 | Pré-conexão toca muda enquanto toca |
| `17c49a4` | 10-22 | **Ausente após 30 s parado**, com visto por último; som de aguardar conexão menor |
| `6117545` | 10-25 | Chamada sem atraso ao atender: a voz sai no clique, dos dois lados |
| `c5487a9` | 10-26 | Atender entra na chamada e troca a tela no clique |
| `edb1785` | 10-26 | "Conectando o vídeo..." no tile; sinais 57 **`escolhendo`** e **`vendo`** |
| `1dab7dd` | 10-27 | Textos legíveis nos tiles no tema escuro |

Funcionalidades novas (IDs do doc 03): CON-14…18, MSG-21…26, ENV-24…30, ANX-16…20, CHA-25…27, PRE-02, PRE-03, ATV-04, ATV-05, CFG-09…14, GER-08…10, SIP-06, AUT-11. A §7 do doc 03 (comportamentos de desktop) foi revalidada no `1dab7dd`.

---

## 4. O que o Android aprendeu com essas mudanças (vale para o desktop desde o início)

O Android implementou cada mudança e registrou o que quebrou. As lições viram requisitos do app novo:

1. **Respostas de postagem e o contador de não lidas** (FC-316): a resposta de postagem não pode deixar a conversa com não lidas que o usuário não consegue "ler".
2. **Figurinhas Noto** (FC-417): o web passou a usar só o pacote Noto (Lottie); o desktop usa o mesmo pacote e os mesmos identificadores. O Iron já traz 55 emojis animados Noto (`iron-vector`), mas não necessariamente os mesmos do web (doc 04).
3. **"Chamar de novo" precisa tocar** (FC-724): o servidor manda um WS 51 de uma chamada que o cliente já conhece; o gerenciador de chamadas não pode descartá-lo como duplicado.
4. **Pré-conexão enquanto toca** (`d244fc8`, `30035bb`, `6117545`): o web já conecta a mídia enquanto toca, mudo, para a voz sair no clique; o desktop deve seguir o mesmo protocolo (doc 03 §5.10).
5. **Sinais 57 desconhecidos** (`escolhendo`, `vendo`): ignorar com segurança o que não conhece.
6. **Presença por estado de uso** (`b8ea0c2`, `17c49a4`, `331083b`): o "parado" depois de 30 s sem uso, e o `conversa_id: null` ao sair da conversa — no desktop, também ao minimizar para a bandeja e ao bloquear a sessão.
7. **Permissões de uso** (`ef13c22`): o servidor confere em cada rota; o cliente precisa esconder o que a pessoa não pode e mostrar a recusa (403) sem quebrar.
8. **`urls` do ICE em lista** (`383eaaa`): aceitar lista e texto.

---

## 5. O que ficou velho nos documentos e no código do FMX

| Peça | Situação |
|---|---|
| `docs/auditoria-2026-10/01` e `03` | Substituídos pelos docs 01 e 03 desta pasta (cópia datada do Android + desktop) |
| `docs/auditoria-2026-10/05`, `06`, `07` | Valem como histórico e como fonte dos requisitos de desktop (WIN-01–WIN-33, que viraram DSK-xx no doc 05 desta pasta) |
| `docs/auditoria-2026-10/08` | Substituído pelo doc 08 desta pasta (numeração única S1–S42 + desktop) |
| `core/contrato/*.pas` (Delphi, `nova-base`) | Congelado. Escrito contra `779c8ed`: não conhece os WS 8 e 63–67, a presença com estado, o conteúdo tipo 9, as permissões de uso nem o `urls` em lista |
| `testes/fixtures/*.json` (`nova-base`) | Respostas reais do servidor de desenvolvimento, higienizadas: **continuam úteis** para os testes do app novo, mas faltam campos novos (presença com estado, `chamada`/`emoji` da conversa, conteúdos tipo 9…). Recapturar na Etapa 1 (doc 06) |
| `docs/design/cores.md` | Continua a fonte das cores (é a paleta do FMX, usada também pelo Android) |
