// Recursos do Conversa por plataforma (2026-11-27).
// Estados: s = Sim, p = Parcial, t = Pronto (falta ligar ou testar), n = Não, x = não se aplica.
// I(id, nome, web, android, desktop, {w, a, d}) — as notas dizem o que falta.
const I = (id, nome, w, a, d, n = {}) => ({ id, nome, w, a, d, n });
const S = (nome, itens) => ({ nome, itens });
const G = (nome, sub) => ({ nome, sub });

const IA = 'falta conferir com um servidor de IA de verdade';

module.exports = [
  G('Conta e sessão', [
    S('Entrar e manter a sessão', [
      I('AUT-01', 'Login', 's', 's', 's'),
      I('AUT-02', 'Cadastro ("Criar conta", escondido com o cadastro fechado)', 's', 's', 's'),
      I('AUT-03', 'Sessão resiliente (401 volta ao login; outro erro tenta de novo)', 's', 's', 's'),
      I('AUT-04', 'Registro do dispositivo', 's', 's', 's', { d: 'sem o token do FCM, que o desktop não usa' }),
      I('AUT-05', 'Sair da conta', 's', 's', 's'),
      I('DSK-01', 'Endereço do servidor, "Testar conexão" e assistente na primeira execução', 'x', 'x', 's'),
      I('DSK-23', 'Só o token guardado, cifrado no cofre do sistema (DPAPI); nunca a senha', 'x', 'x', 's'),
      I('DSK-38', 'Aviso antes de a sessão vencer ("Sua sessão vence às hh:mm") e login ao vencer', 'x', 'x', 's'),
      I('DSK-40', 'Login sempre com o mesmo dispositivo e nunca relogar sozinho', 'x', 'x', 's'),
    ]),
    S('Perfil', [
      I('AUT-06', 'Editar perfil (nome e e-mail)', 's', 's', 's'),
      I('AUT-07', 'Alterar senha', 's', 's', 's'),
      I('AUT-08', 'Foto do perfil (enviar, recortar, remover)', 's', 's', 's'),
      I('AUT-09', 'Permissões do próprio usuário (mostrar Sistema e Acessos)', 's', 's', 's'),
      I('AUT-10', 'Ver o perfil de outra pessoa', 's', 's', 's'),
      I('AUT-11', '"Usuário desde"', 's', 's', 's'),
    ]),
  ]),

  G('Conversas e contatos', [
    S('Lista de conversas', [
      I('CON-01', 'Lista de conversas (prévia, não lidas, fixadas, arquivadas, "Chamadas (N)", digitando)', 's', 's', 'p',
        { d: 'a lista mostra a inicial ou o emoji, não a foto da pessoa ou do grupo' }),
      I('CON-02', 'Filtro da lista e "Nova conversa"', 's', 's', 's'),
      I('CON-03', 'Fixar, desafixar e reordenar arrastando', 's', 's', 's'),
      I('CON-04', 'Arquivar e desarquivar', 's', 's', 's'),
      I('CON-05', 'Menu da conversa (clique direito e "Mais opções")', 's', 's', 's', { d: 'a tecla Menu do teclado não abre (IR-36); o Shift+F10 abre' }),
      I('CON-13', 'Lista atualizada em tempo real', 's', 's', 's'),
    ]),
    S('Contatos e conversas diretas', [
      I('CON-11', 'Contatos (relidos quando mudam e na reconexão)', 's', 's', 's'),
      I('CON-06', 'Abrir ou criar a conversa direta', 's', 's', 's'),
      I('CON-16', 'Conversa com bot de IA (pílula "Bot")', 's', 's', 's'),
    ]),
    S('Grupos', [
      I('CON-07', 'Criar grupo (nome, membros, imagem ou emoji)', 's', 's', 's'),
      I('CON-08', 'Dados do grupo: renomear, adicionar e remover membros', 'p', 'p', 'p',
        { w: 'mostra "Remover" para os outros, mas o servidor recusa (S15)', a: 'sem remover outro membro (o servidor só aceita sair; S15)', d: 'sem remover outro membro (o servidor só aceita sair; S15)' }),
      I('CON-15', 'Imagem ou emoji do grupo', 's', 's', 'p', { d: 'a imagem aparece no painel do grupo, não na lista nem no cabeçalho do chat' }),
    ]),
    S('Conversa aberta', [
      I('CON-09', 'Cabeçalho do chat (avatar, presença, membros, digitando, botões)', 's', 's', 'p', { d: 'o avatar mostra a inicial ou o emoji, não a foto' }),
      I('CON-12', 'Abrir a conversa pela notificação ou por link (conversa://)', 's', 's', 'p',
        { d: 'o clique no toast com o app fechado espera a IR-19; com o app aberto ou na bandeja, abre' }),
      I('CON-10', 'Abrir a conversa em outra janela', 'p', 'n', 'n',
        { w: 'na janela separada os botões de ligar não funcionam e o som pode tocar duas vezes', a: 'avaliar na etapa 9 (Bubbles)', d: 'Etapa 9 (9.6)' }),
      I('CON-14', 'Resumo da conversa por IA', 's', 't', 't', { a: IA, d: IA }),
    ]),
    S('Pastas de mensagens', [
      I('CON-17', 'Pastas na conversa direta (criar, renomear, cor, compartilhar, excluir)', 's', 's', 's'),
      I('MSG-24', 'Pasta aberta por cima do chat', 's', 's', 's'),
      I('MSG-23', 'Marcas das pastas na bolha', 's', 's', 's'),
      I('ENV-29', 'Selecionar mensagens e pôr na pasta', 's', 's', 'p', { d: 'pelo menu e pelo Ctrl + clique; sem arrastar a seleção até a pasta' }),
      I('CON-18', 'Sugestões de pasta pela IA', 's', 't', 't', { a: IA, d: IA }),
    ]),
  ]),

  G('Mensagens', [
    S('Exibição e leitura', [
      I('MSG-01', 'Carregar e paginar nos dois sentidos', 's', 's', 's'),
      I('MSG-02', 'Separadores de dia e nome do remetente no grupo', 's', 's', 's'),
      I('MSG-03', 'Linha "Últimas" (não lidas)', 's', 's', 's'),
      I('MSG-04', 'Marcar como visualizada (só as visíveis, com a janela focada)', 's', 's', 's'),
      I('MSG-05', '"Ir para o final" e "Há novas mensagens"', 's', 's', 's'),
      I('MSG-06', 'Ir para uma mensagem (contexto e destaque)', 's', 's', 's'),
      I('MSG-07', 'Tipos de bolha (texto, oculta, chamada, imagem, figurinha, código, emoji…)', 's', 's', 's'),
      I('MSG-08', 'Ícone de status (enviando, ✓, ✓✓, ✓✓ azul)', 's', 's', 's'),
      I('MSG-10', 'Status em tempo real', 's', 's', 's'),
      I('MSG-09', 'Detalhe do status (quem recebeu, viu, ouviu)', 's', 's', 'p', { d: 'os dados prontos; falta o painel ao passar o mouse no ✓ (7.23)' }),
      I('MSG-11', 'Links clicáveis', 's', 's', 's'),
      I('MSG-12', 'Menções na bolha (cartão no hover, clique abre a direta)', 's', 's', 's'),
      I('MSG-16', 'Mensagem oculta (revelar com clique, Enter ou Espaço)', 's', 's', 's'),
      I('MSG-19', 'Citação de resposta e de encaminhada (até 5 níveis)', 's', 's', 's'),
      I('MSG-21', 'Confirmação de leitura na bolha', 's', 's', 's'),
      I('MSG-17', 'Mensagens agendadas (relógio no campo e lista)', 's', 's', 's'),
    ]),
    S('Conteúdos especiais', [
      I('MSG-13', 'Mensagem de chamada (com "Ligar de novo")', 's', 's', 's'),
      I('MSG-14', 'Mensagem só de emojis (fonte grande)', 's', 's', 's'),
      I('MSG-15', 'Blocos de código (realce, copiar, recolher) e Markdown', 's', 's', 'p',
        { d: 'Markdown e realce prontos; faltam o cabeçalho com "Copiar"/"Recolher" (IR-86) e o realce de sql, html, css e bash (IR-87)' }),
      I('MSG-26', 'Tabelas CSV e TSV nos blocos de código', 's', 's', 'p', { d: 'o leitor da tabela está pronto; o visual na bolha espera o bloco de código (7.32)' }),
      I('MSG-20', 'Bolha de votação (votar, encerrar, data final)', 's', 's', 's'),
      I('MSG-22', 'Postagem em grupo com as respostas embaixo', 's', 's', 's'),
      I('MSG-25', 'Localização e trajeto na conversa (mapa)', 's', 's', 'n', { d: 'Etapa 8 (8.23)' }),
    ]),
    S('Composição e envio', [
      I('ENV-01', 'Enviar texto (otimista, com fila e "Reenviar")', 's', 's', 's'),
      I('ENV-12', 'Teclado do campo (Enter envia, Shift+Enter quebra, letra fora do campo)', 's', 'x', 's', { a: 'não se aplica ao teclado do celular' }),
      I('ENV-21', 'Campo de mensagem rico (anexo, figurinha e menção no meio do texto)', 's', 'n', 'p',
        { a: 'bloqueado: espera a decisão do campo completo × simplificado (FC-416)', d: 'campo simplificado (texto + faixa de anexos); o completo espera a decisão FC-416 e a IR-30' }),
      I('ENV-23', 'Rascunho por conversa', 's', 's', 's'),
      I('ENV-05', 'Menções no campo (@ abre a lista)', 's', 's', 's'),
      I('ENV-02', 'Atalhos de emoji (:) vira 🙂)', 's', 's', 's'),
      I('ENV-03', 'Seletor de emoji', 's', 's', 'p',
        { a: 'pelo teclado do sistema; nas reações, o seletor do app', d: 'o seletor das reações está pronto; falta o botão "Emoji" no campo, e o grupo das bandeiras ainda aparece (IR-13)' }),
      I('ENV-04', 'Figurinhas animadas (pacote Noto do web)', 's', 's', 's'),
      I('ENV-09', 'Colar código ou texto longo', 's', 's', 'p', { d: 'o código colado entra cercado; o texto com mais de 10 linhas ainda não abre o "Inserir código"' }),
      I('ENV-10', 'Janela "Inserir código"', 's', 's', 'n', { d: 'Etapa 7 (7.29)' }),
      I('ENV-28', 'Código como peça no campo', 's', 'n', 'n', { a: 'bloqueado pela decisão FC-416', d: 'Etapa 7 (7.31)' }),
      I('ENV-15', 'Digitando (enviar e receber)', 's', 's', 's'),
      I('ENV-16', 'Gravando áudio (indicador)', 's', 's', 's'),
      I('ENV-13', 'Agendar mensagem', 's', 's', 's'),
      I('ENV-14', 'Cancelar mensagem agendada', 's', 's', 's'),
      I('ENV-24', 'Pedir confirmação de leitura no envio', 's', 's', 'n', { d: 'o "+" › "Confirmar leitura" ainda não existe (7.19)' }),
      I('ENV-22', 'Criar votação (só em grupo)', 's', 's', 's'),
      I('ENV-26', 'Criar postagem em grupo', 's', 's', 's'),
      I('ENV-30', 'Enviar localização ou trajeto', 's', 's', 'n', { d: 'Etapa 8 (8.24)' }),
      I('ENV-25', 'Sugestão de texto da IA (Tab aceita, Esc descarta)', 's', 't', 't', { a: IA, d: IA }),
    ]),
    S('Ações sobre a mensagem', [
      I('ENV-20', 'Menu de ações (clique direito, Ctrl + clique direito, botão no hover)', 's', 's', 's'),
      I('ENV-17', 'Reações (até 5 por pessoa, chips, "+N", quem reagiu)', 's', 's', 's'),
      I('ENV-06', 'Responder', 's', 's', 's'),
      I('ENV-07', 'Responder no privado', 's', 's', 's'),
      I('ENV-08', 'Encaminhar', 's', 's', 's'),
      I('ENV-19', 'Copiar (texto e imagem)', 's', 's', 's'),
      I('ENV-18', 'Ocultar mensagem (com confirmação)', 's', 's', 's'),
      I('ENV-27', 'Pedir confirmação depois do envio (até 24 h)', 's', 's', 'p', { d: 'pronto; em grupo, falta escolher "Quem precisa confirmar" antes do pedido' }),
    ]),
  ]),

  G('Anexos e mídia', [
    S('Enviar', [
      I('ANX-01', 'Anexos antes de enviar (faixa acima do campo)', 'x', 's', 's', { w: 'substituída no web pelo campo rico (ENV-21)' }),
      I('ANX-02', 'Upload sem repetir (SHA-256), URL assinada e progresso', 's', 's', 's'),
      I('ANX-03', 'Tipo de conteúdo por arquivo (imagem, áudio, gravação, arquivo)', 's', 's', 's'),
      I('ANX-15', 'Prévia da imagem antes de enviar', 'p', 's', 's', { w: 'a janela de prévia existe sem gatilho; a imagem aparece como peça no campo' }),
      I('ANX-20', 'Câmera no "+": foto ou vídeo, com prévia e legenda', 's', 's', 'p', { d: 'a foto está pronta; o vídeo da câmera espera a IR-57' }),
      I('ENV-11', 'Colar imagem (captura de tela)', 's', 's', 's'),
      I('GER-04', 'Arrastar e soltar arquivos ("Solte para enviar o arquivo")', 's', 's', 's'),
      I('DSK-17', 'Arrastar do Explorer e colar arquivos copiados no Explorer', 's', 'x', 's'),
    ]),
    S('Ver e baixar', [
      I('ANX-04', 'Visualizador de imagens e vídeos (galeria, zoom, legenda)', 's', 's', 'p', { d: 'GIF animado mostra só o primeiro quadro (IR-11); sem a pinça do touchpad (IR-12)' }),
      I('ANX-05', 'Vídeo na conversa (prévia e play)', 's', 's', 'p', { d: 'toca no visualizador; faltam volume até 200%, velocidade, tela cheia e tocar na própria bolha' }),
      I('ANX-06', 'Visualizador de PDF', 's', 's', 's'),
      I('ANX-07', 'HTML isolado', 's', 's', 's', { d: 'abre no navegador padrão, a partir de uma cópia marcada como da internet' }),
      I('ANX-16', 'Visualizador do Office (.docx, .xlsx, .pptx)', 's', 'x', 'p', { a: 'no celular, "Abrir com…"', d: '.docx e .xlsx no app; o .pptx abre no programa do sistema' }),
      I('ANX-08', 'Diagramas Mermaid nos blocos', 's', 's', 'n', { d: 'mostra o código; o desenho espera a IR-10 (9.9)' }),
      I('ANX-09', 'Baixar (salvar, abrir)', 's', 's', 's'),
      I('ANX-14', 'URLs assinadas e renovação', 's', 's', 's'),
      I('MSG-18', 'Modo conexão lenta (baixar mídia só ao clicar)', 's', 's', 'p', { d: 'pronto no núcleo; a chave ainda não está nas Configurações' }),
      I('DSK-31', 'Cache local com limite, salvar sem mover e com a marca da internet', 'x', 'x', 's'),
    ]),
    S('Áudio', [
      I('ANX-10', 'Player de áudio (um por vez, posição, onda, "não ouvido")', 's', 's', 's'),
      I('ANX-11', 'Gravação de áudio (segurar, travar, pausar, ouvir antes)', 's', 's', 's'),
      I('ANX-12', 'Transcrição de áudio', 's', 's', 't', { d: 'pronta; falta conferir com o transcritor do servidor' }),
      I('ANX-18', 'Velocidade do áudio (1x a 3x)', 's', 's', 's'),
      I('ANX-19', 'Áudios em sequência', 's', 's', 's'),
    ]),
    S('Anexos guardados', [
      I('ANX-13', 'Página de Anexos (filtros, grade, paginação)', 's', 'p', 's', { a: 'falta a de todas as conversas (FC-424)' }),
      I('ANX-17', 'Espaço usado', 's', 's', 's'),
    ]),
  ]),

  G('Chamadas', [
    S('Ligar e atender', [
      I('CHA-01', 'Iniciar chamada de voz ou de vídeo', 's', 's', 't', { d: 'toca e conecta pela sinalização; a mídia está pronta atrás da feature "nativa", desligada no app' }),
      I('CHA-03', 'Chamada recebida (toque, aviso, janela própria)', 's', 's', 't', { d: 'toca e abre a janela; sem a mídia ligada não há áudio' }),
      I('CHA-04', 'Atender (sem mídia se falhar; "Atender só assistindo")', 's', 's', 't', { d: 'os botões prontos; a queda para só áudio espera a mídia' }),
      I('CHA-05', 'Recusar', 's', 's', 's'),
      I('CHA-06', 'Ocupado: recusa automática', 's', 's', 's'),
      I('CHA-07', 'Atendida ou recusada em outro aparelho', 's', 's', 's'),
      I('CHA-08', 'Chamadas pendentes ao conectar (mais de 25 s vira perdida)', 's', 's', 's'),
      I('CHA-09', 'Cancelar enquanto chama', 's', 's', 's'),
      I('CHA-27', 'Chamada já conectada enquanto toca (pré-conexão)', 's', 'p', 'n', { a: 'atende já publicando; não prepara a chamada durante o toque', d: 'Etapa 6 (6.23)' }),
      I('CHA-02', 'Iniciar compartilhando a tela', 's', 'n', 'n', { a: 'etapa 9', d: 'Etapa 6 (6.31)' }),
    ]),
    S('Durante a chamada', [
      I('CHA-10', 'Entrada e saída dos outros, fim da chamada', 's', 's', 't', { d: 'as regras prontas e testadas; assinar o áudio de quem entra espera a mídia' }),
      I('CHA-11', 'Controles (microfone, câmera, saída, sair)', 's', 's', 't', { d: 'a janela e os botões prontos; sem a mídia ligada, o mudo e a câmera não têm efeito' }),
      I('CHA-13', 'Janela flutuante e faixa "voltar para a chamada"', 's', 's', 'p', { d: 'janela e faixa prontas; os botões na miniatura da barra de tarefas esperam a IR-80' }),
      I('CHA-12', 'Modos de exibição (grade, destaque, tela única)', 's', 's', 'n', { d: 'Etapa 6 (6.18)' }),
      I('CHA-16', 'Passar de áudio para vídeo ("Apenas assistir / Transmitir também")', 's', 's', 'n', { d: 'Etapa 6 (6.18)' }),
      I('CHA-14', 'Adicionar participante', 's', 's', 'n', { d: 'Etapa 6 (6.19)' }),
      I('CHA-25', 'Convidados fora da chamada ("Chamando...", "Chamar de novo")', 's', 's', 'p', { d: 'o "Chamar de novo" do outro lado toca aqui; a grade com os convidados falta (6.28)' }),
      I('CHA-19', 'Indicador de fala', 's', 's', 'n', { d: 'Etapa 6 (6.25)' }),
      I('CHA-21', 'Somente recepção', 's', 's', 'n', { d: 'Etapa 6 (6.26)' }),
      I('CHA-23', 'Áudio remoto estável (independe da janela)', 's', 's', 'n', { d: 'Etapa 6 (6.14), com a mídia' }),
      I('CHA-20', 'Qualidade da chamada (ruído, eco, ganho, bitrate, resolução)', 's', 's', 't', { d: 'a aba e o SDP prontos; valem quando a mídia for ligada' }),
      I('DSK-30', 'Escolher microfone, alto-falante e câmera, e lembrar a escolha', 'n', 'n', 't',
        { w: 'o web usa sempre o padrão do sistema', a: 'a tela Dispositivos está fora do TODO do Android', d: 'a lista e a escolha prontas; na chamada, espera a mídia' }),
      I('DSK-41', 'Socket aberto durante a chamada, mesmo quando a regra D14 fecharia', 'x', 'x', 's'),
    ]),
    S('Tela e ponteiro', [
      I('CHA-15', 'Compartilhar a tela (com o áudio do sistema)', 's', 'n', 'n', { a: 'etapa 9', d: 'Etapa 6 (6.31)' }),
      I('CHA-17', 'Ponteiro remoto sobre a tela compartilhada', 's', 's', 'n', { d: 'Etapa 6 (6.27)' }),
    ]),
    S('Chat e histórico', [
      I('CHA-18', 'Chat da chamada', 's', 's', 'n', { d: 'o botão existe, travado; Etapa 6 (6.21)' }),
      I('CHA-24', 'Chat completo da chamada', 's', 's', 'n', { d: 'Etapa 6 (6.24)' }),
      I('CHA-26', 'Chat da ligação só leitura (na bolha e no histórico)', 's', 's', 'n', { d: 'Etapa 6 (6.29)' }),
      I('CHA-22', 'Histórico de chamadas (abas, filtros, "ligar de novo")', 's', 's', 's'),
    ]),
    S('Telefonia (ramal SIP)', [
      I('SIP-01', 'Ramal: estado do registro e "Reconectar"', 's', 'n', 'n', { a: 'etapa 9', d: 'Etapa 9 (9.7)' }),
      I('SIP-02', 'Registro automático do ramal', 's', 'n', 'n', { a: 'etapa 9', d: 'espera a escolha da pilha SIP (9.11)' }),
      I('SIP-03', 'Discador com DTMF', 's', 'n', 'n', { a: 'etapa 9', d: 'Etapa 9 (9.11)' }),
      I('SIP-04', 'Chamada SIP recebida', 's', 'n', 'n', { a: 'etapa 9', d: 'Etapa 9 (9.11)' }),
      I('SIP-05', 'Mídia do SIP pelo STUN e TURN do PABX', 's', 'n', 'n', { a: 'etapa 9', d: 'Etapa 9 (9.11)' }),
      I('SIP-06', 'Ramal de cada pessoa pelo administrador', 's', 'n', 's', { a: 'etapa 9 (FC-817)' }),
    ]),
  ]),

  G('Notificações', [
    S('Avisos de mensagem', [
      I('NOT-01', 'Som de mensagem (menos na conversa aberta e nas arquivadas)', 's', 's', 's'),
      I('NOT-02', 'Notificação por conversa (título, resumo, foto, ações)', 's', 's', 's'),
      I('NOT-03', 'Fechar a notificação ao ler ou arquivar', 's', 's', 's'),
      I('NOT-04', 'Avisos com o app em segundo plano', 's', 'p', 's',
        { w: 'por push (FCM)', a: 'conexão própria em segundo plano; o FCM está bloqueado', d: 'sem FCM: o app fica na bandeja com a conexão aberta e, fechada pela regra D14, consulta o servidor' }),
      I('NOT-05', 'Notificação de chamada', 's', 's', 's', { d: 'janela própria no topo e toast' }),
      I('NOT-06', 'Pedido de permissão (notificação, microfone, câmera)', 's', 's', 's', { d: 'mostra o estado no Windows e avisa no momento do uso' }),
    ]),
    S('Sons e silêncio', [
      I('DSK-06', 'Sons do web (mensagem, toque, chamando) com mudo e saída escolhida', 'x', 'x', 'p', { d: 'os três sons, o mudo geral e a saída; sem o mudo por conversa' }),
      I('DSK-07', '"Não perturbe" do app (com prazo) e respeito ao "não incomodar" do Windows', 'x', 'x', 's'),
    ]),
  ]),

  G('Presença', [
    S('Quem está por perto', [
      I('PRE-01', 'Presença: ativo, ausente, offline', 's', 's', 's'),
      I('PRE-02', 'Presença enviada pelo cliente e o próprio status', 's', 's', 's'),
      I('PRE-03', '"Visto por último" e "nesta conversa"', 's', 's', 's'),
      I('DSK-34', 'Presença pela janela visível, pela entrada e pela sessão desbloqueada', 'x', 'x', 's'),
      I('DSK-14', 'Ociosidade e bloqueio da sessão do Windows', 'x', 'x', 's'),
    ]),
  ]),

  G('Atividades', [
    S('Atividades', [
      I('ATV-01', 'Tela de atividades', 's', 's', 's'),
      I('ATV-02', 'Contador de novas', 's', 's', 's'),
      I('ATV-03', 'Gerar chamada perdida', 's', 's', 's'),
      I('ATV-04', 'Concluir a atividade à mão', 's', 's', 's'),
      I('ATV-05', 'Reação vista na tela conclui a atividade', 's', 's', 'p', { d: 'o núcleo está pronto; o chat ainda não avisa as reações vistas (8.4)' }),
    ]),
  ]),

  G('Pesquisa', [
    S('Pesquisa', [
      I('PES-01', 'Pesquisa na conversa (inclui os chats das ligações)', 's', 's', 's'),
      I('PES-02', 'Pesquisa em todos os chats', 's', 's', 's'),
    ]),
  ]),

  G('Configurações', [
    S('Preferências', [
      I('CFG-01', 'Tela de Configurações (menus e abas)', 's', 's', 's', { d: 'com as abas próprias do desktop: Servidor, Notificações e sons, Inicialização, Registro do app' }),
      I('CFG-02', 'Tema claro e escuro', 's', 's', 's'),
      I('DSK-13', 'Seguir o tema do Windows, com as cores centralizadas', 'x', 'x', 's'),
      I('CFG-10', 'Temas prontos e cores dos balões', 's', 'n', 's', { a: 'decidido não fazer (só as cores do projeto)' }),
      I('CFG-05', 'Cores personalizadas', 's', 'n', 's', { a: 'decidido não fazer (só as cores do projeto)' }),
      I('CFG-03', 'Dispositivos (sessão atual; microfones, saídas, câmeras)', 's', 'n', 's', { a: 'fora do TODO do Android' }),
      I('CFG-04', 'Permissões', 's', 's', 's'),
      I('CFG-06', 'Qualidade das chamadas (= CHA-20)', 's', 's', 't', { d: 'a aba pronta; vale quando a mídia for ligada' }),
      I('CFG-09', 'Privacidade (aparecer offline, visto por último, "nesta conversa")', 's', 's', 's'),
      I('DSK-37', 'Aviso: com o desktop em uso, o celular não recebe notificações', 'x', 'x', 's'),
      I('GER-10', 'Ocultar a barra de navegação', 's', 'x', 's', { a: 'só em tela larga' }),
    ]),
    S('Administração', [
      I('CFG-07', 'Sistema: parâmetros do servidor e IA', 's', 'p', 's', { a: 'falta a seção "Inteligência artificial" (FC-812)' }),
      I('CFG-08', 'Acessos: permissões por pessoa', 's', 's', 's'),
      I('CFG-11', 'Usuários: cadastrar pessoas e bots', 's', 'n', 's', { a: 'avaliar (FC-815)' }),
      I('CFG-12', 'Bots de IA (instruções, ferramentas, conhecimento)', 's', 'n', 'n', { a: 'avaliar (FC-815)', d: 'Etapa 8 (8.18)' }),
      I('CFG-13', 'Ferramentas externas dos bots', 's', 'n', 'n', { a: 'avaliar (FC-815)', d: 'Etapa 8 (8.18)' }),
      I('CFG-14', 'Base de conhecimento dos bots', 's', 'n', 'n', { a: 'avaliar (FC-815)', d: 'Etapa 8 (8.18)' }),
    ]),
  ]),

  G('Integração com o sistema', [
    S('Bandeja e janela', [
      I('DSK-03', 'Ícone na bandeja ("Abrir Conversa", "Não perturbe", "Sair do Conversa", não lidas)', 'x', 'x', 's'),
      I('DSK-04', 'Fechar esconde na bandeja; "Sair do Conversa" encerra de verdade', 'x', 'x', 's'),
      I('DSK-09', 'Instância única (a segunda abertura traz a primeira)', 'x', 'x', 's'),
      I('DSK-25', 'Barra de título do sistema (Snap Layouts, arrastar, Alt+Espaço)', 'x', 'x', 's'),
      I('DSK-10', 'Vários monitores e DPI alto (posição lembrada)', 'x', 'x', 's', { d: 'a conferência de 100% a 200% e entre monitores espera uma pessoa' }),
      I('DSK-16', 'Janela de conversa separada no mesmo processo (= CON-10)', 'p', 'n', 'n', { w: 'ver CON-10', a: 'ver CON-10', d: 'Etapa 9 (9.6)' }),
    ]),
    S('Notificações do Windows', [
      I('DSK-05', 'Toasts na Central de Notificações, um por conversa, com "Responder" e "Marcar como lida"', 'x', 'x', 'p',
        { d: 'o "Responder" abre a conversa com o campo focado; responder digitando no próprio toast espera a IR-19' }),
      I('DSK-11', 'Barra de tarefas: contador de não lidas e piscar', 'x', 'x', 's'),
      I('DSK-15', 'Contador da barra com descrição acessível ("3 mensagens não lidas")', 'x', 'x', 'p', { d: 'o contador pronto; a descrição para o Narrador espera a IR-61' }),
    ]),
    S('Atalhos e entrada', [
      I('DSK-08', 'Iniciar com o Windows, minimizado na bandeja', 'x', 'x', 's'),
      I('DSK-28', 'Protocolo conversa:// (abre a conversa e a mensagem)', 'x', 'x', 's'),
      I('DSK-28', 'Jump List ("Nova conversa", "Sair do Conversa")', 'x', 'x', 's'),
      I('DSK-12', 'Atalhos globais (Ctrl+F, Ctrl+K, Ctrl+Tab, Ctrl+, …) e a tabela no "Sobre"', 'n', 'x', 's', { w: 'o web não tem atalhos globais' }),
      I('DSK-27', 'Zoom da interface (Ctrl+=, Ctrl+−, Ctrl+0, Ctrl+roda)', 'x', 'x', 's'),
      I('DSK-33', 'Só pt-BR, com datas e horas em formato fixo', 's', 's', 's'),
      I('GER-05', 'Menu de contexto (clique direito; o nativo só nos campos)', 's', 's', 's', { a: 'pelo toque longo' }),
    ]),
  ]),

  G('Distribuição', [
    S('Instalar e atualizar', [
      I('DSK-18', 'Instalador por usuário, sem administrador, com desinstalação limpa', 'x', 'x', 't',
        { d: 'configurado; falta o NSIS na máquina; o atalho com o AUMID e a limpeza de todas as chaves esperam as IR-132 a IR-134' }),
      I('DSK-28', 'Atalho no Menu Iniciar com o AppUserModelID', 'x', 'x', 't', { d: 'o AUMID no processo está pronto; no atalho do instalador, espera a IR-132' }),
      I('DSK-19', 'Atualização automática (verificar, baixar, validar a assinatura)', 'x', 'x', 'n', { d: 'Etapa 9 (9.4)' }),
      I('DSK-20', 'Assinatura de código e versão no executável', 'x', 'x', 't', { d: 'a versão já vai no exe; a assinatura espera o certificado do responsável' }),
      I('DSK-32', 'Avisos de licença de terceiros no "Sobre"', 'x', 'x', 's'),
      I('DSK-26', 'Alvo único x64 e dependências nativas com versão fixa', 'x', 'x', 's'),
      I('FC-910', 'Linux e macOS (mesmo código)', 'x', 'x', 'n', { d: 'Etapa 9 (9.15); hoje, só Windows' }),
    ]),
  ]),

  G('Qualidade e segurança', [
    S('Conexão e tempo real', [
      I('DSK-24', 'Reconexão após suspensão e troca de rede, com ressincronização', 'x', 'x', 's'),
      I('DSK-39', 'Um só WebSocket por instância (sem som nem toast em dobro)', 'x', 'x', 's'),
      I('DSK-35', 'Fechar o socket com a sessão bloqueada, suspensa ou 10 min parada (regra D14)', 'x', 'x', 's'),
      I('DSK-36', 'Com o socket fechado, consultar o servidor a cada 30 s e avisar', 'x', 'x', 's'),
      I('GER-02', 'Faixa "Conexão em tempo real indisponível"', 's', 's', 's'),
      I('GER-08', 'Recursos do servidor (IA, transcrição…)', 's', 's', 's'),
    ]),
    S('Segurança', [
      I('DSK-02', 'Certificado sempre validado, pelas raízes do sistema', 'x', 'x', 's'),
      I('DSK-29', 'Rede e disco fora da thread da interface', 'x', 'x', 's'),
      I('GER-09', 'Permissões de uso (esconder, travar, mostrar o 403)', 's', 's', 's'),
    ]),
    S('Experiência e diagnóstico', [
      I('GER-01', 'Erros com mensagens amigáveis', 's', 's', 's'),
      I('GER-03', 'Diálogo de confirmação próprio (variante perigo)', 's', 's', 's'),
      I('GER-07', 'Avatares com a inicial ou o emoji quando não há foto', 's', 's', 's'),
      I('GER-06', 'Tela "Em desenvolvimento"', 's', 'x', 'x', { a: 'não replicar', d: 'não replicar' }),
      I('DSK-21', 'Registro e diagnóstico ("Abrir pasta", "Copiar diagnóstico" sem dados sigilosos)', 'x', 's', 's'),
      I('DSK-22', 'Acessibilidade (teclado, foco visível, contraste, Narrador)', 'x', 'x', 'p', { d: 'o teclado e o foco estão nas telas; a leitura pelo Narrador nunca foi conferida (IR-26)' }),
    ]),
  ]),
];
