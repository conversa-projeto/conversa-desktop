
/// O form frmChat: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmChat {
    pub form: Form,
    pub dlgAnexos: OpenDialog,
    pub pnlCabecalho: Panel,
    pub btnPesquisar: Button,
    pub btnPastas: Button,
    pub btnParticipantes: Button,
    pub btnChamadaVideo: Button,
    pub btnChamadaVoz: Button,
    pub pnlAvatar: Panel,
    pub lytAvatarChat: Layout,
    pub lytTextos: Layout,
    pub lytLinhaTitulo: Layout,
    pub lblTitulo: Label,
    pub bdgBot: Badge,
    pub lytSubtitulo: Layout,
    pub actGravando: ActivityIndicator,
    pub actDigitando: ActivityIndicator,
    pub lblGravando: Label,
    pub lblDigitando: Label,
    pub lblNestaConversa: Label,
    pub lblSubtitulo: Label,
    pub pnlDivisorCabecalho: Panel,
    pub lytMensagens: Layout,
    pub bnrAvisoChat: Banner,
    pub lstMensagens: VirtualList,
    pub pnlMensagem: Panel,
    pub lytDia: Layout,
    pub pnlDia: Panel,
    pub lblDia: Label,
    pub lytUltimas: Layout,
    pub pnlTracoUltimas: Panel,
    pub pnlRotuloUltimas: Panel,
    pub lblUltimas: Label,
    pub lytVaoRemetente: Layout,
    pub lblRemetente: Label,
    pub pnlBolhaOutro: Panel,
    pub lytAudiosOutro: Layout,
    pub lytAudioOutro: Layout,
    pub lblNomeAudioOutro: Label,
    pub lytTocadorOutro: Layout,
    pub btnTocarOutro: Button,
    pub actBaixandoAudioOutro: ActivityIndicator,
    pub wavAudioOutro: Waveform,
    pub lytTempoAudioOutro: Layout,
    pub lblHoraAudioOutro: Label,
    pub lblTempoAudioOutro: Label,
    pub lytTranscricaoOutro: Layout,
    pub lblTranscricaoOutro: Label,
    pub lytTranscrevendoOutro: Layout,
    pub actTranscrevendoOutro: ActivityIndicator,
    pub lblTranscrevendoOutro: Label,
    pub btnTranscreverOutro: Button,
    pub lblErroTranscricaoOutro: Label,
    pub mdTextoOutro: Markdown,
    pub lblHoraOutro: Label,
    pub pnlEmojiOutro: Panel,
    pub lblEmojiOutro: Label,
    pub pnlHoraEmojiOutro: Panel,
    pub lblHoraEmojiOutro: Label,
    pub pnlOcultaOutro: Panel,
    pub lblReveladaOutro: Label,
    pub mdReveladaOutro: Markdown,
    pub lytOcultaOutro: Layout,
    pub icoOcultaOutro: Icon,
    pub lblOcultaOutro: Label,
    pub lblHoraOcultaOutro: Label,
    pub pnlChamadaOutro: Panel,
    pub lytCabecalhoChamadaOutro: Layout,
    pub pnlIconeChamadaOutro: Panel,
    pub icoChamadaOutro: Icon,
    pub lytTextosChamadaOutro: Layout,
    pub lblDetalheChamadaOutro: Label,
    pub lblTituloChamadaOutro: Label,
    pub lblParticipantesChamadaOutro: Label,
    pub lblHoraChamadaOutro: Label,
    pub lytPastasOutro: FlowLayout,
    pub pnlMarcaOutro1: Panel,
    pub pnlMarcaOutro2: Panel,
    pub pnlMarcaOutro3: Panel,
    pub pnlPostagem: Panel,
    pub lytCabecalhoPostagem: Layout,
    pub lytLinhaPostagem: Layout,
    pub icoPostagem: Icon,
    pub lblPostagem: Label,
    pub lblAutorPostagem: Label,
    pub lblTituloPostagem: Label,
    pub pnlDivisorPostagem: Panel,
    pub lytConteudoPostagem: Layout,
    pub mdTextoPostagem: Markdown,
    pub lblHoraPostagem: Label,
    pub pnlDivisorRespostas: Panel,
    pub pnlRespostasPostagem: Panel,
    pub lytContagemPostagem: Layout,
    pub btnVerTodasPostagem: Button,
    pub lblContagemPostagem: Label,
    pub pnlNovasPostagem: Panel,
    pub lblNovasPostagem: Label,
    pub lytRespostasPostagem: Layout,
    pub lytRespostaPostagem: Layout,
    pub lytCabecaResposta: Layout,
    pub lblNomeResposta: Label,
    pub lblHoraResposta: Label,
    pub icoEnviandoResposta: Icon,
    pub mdTextoResposta: Markdown,
    pub lblApagadaResposta: Label,
    pub lytFalhaResposta: Layout,
    pub lblNaoEnviadaResposta: Label,
    pub btnReenviarResposta: Button,
    pub btnApagarResposta: Button,
    pub lytAvatarResposta: Layout,
    pub btnResponderPostagem: Button,
    pub lytLinhaPropria: Layout,
    pub pnlBolhaPropria: Panel,
    pub lytAudiosPropria: Layout,
    pub lytAudioPropria: Layout,
    pub lblNomeAudioPropria: Label,
    pub lytTocadorPropria: Layout,
    pub btnTocarPropria: Button,
    pub actBaixandoAudioPropria: ActivityIndicator,
    pub wavAudioPropria: Waveform,
    pub lytTempoAudioPropria: Layout,
    pub lblHoraAudioPropria: Label,
    pub lblTempoAudioPropria: Label,
    pub lytTranscricaoPropria: Layout,
    pub lblTranscricaoPropria: Label,
    pub lytTranscrevendoPropria: Layout,
    pub actTranscrevendoPropria: ActivityIndicator,
    pub lblTranscrevendoPropria: Label,
    pub btnTranscreverPropria: Button,
    pub lblErroTranscricaoPropria: Label,
    pub mdTextoPropria: Markdown,
    pub lblHoraPropria: Label,
    pub pnlEmojiPropria: Panel,
    pub lblEmojiPropria: Label,
    pub pnlHoraEmojiPropria: Panel,
    pub lblHoraEmojiPropria: Label,
    pub pnlOcultaPropria: Panel,
    pub lblReveladaPropria: Label,
    pub mdReveladaPropria: Markdown,
    pub lytOcultaPropria: Layout,
    pub icoOcultaPropria: Icon,
    pub lblOcultaPropria: Label,
    pub lblHoraOcultaPropria: Label,
    pub pnlChamadaPropria: Panel,
    pub lytCabecalhoChamadaPropria: Layout,
    pub pnlIconeChamadaPropria: Panel,
    pub icoChamadaPropria: Icon,
    pub lytTextosChamadaPropria: Layout,
    pub lblDetalheChamadaPropria: Label,
    pub lblTituloChamadaPropria: Label,
    pub lblParticipantesChamadaPropria: Label,
    pub lblHoraChamadaPropria: Label,
    pub lytStatusPropria: Layout,
    pub lytPastasPropria: FlowLayout,
    pub pnlMarcaPropria1: Panel,
    pub pnlMarcaPropria2: Panel,
    pub pnlMarcaPropria3: Panel,
    pub icoEnviando: Icon,
    pub icoEnviada: Icon,
    pub icoEntregue: Icon,
    pub icoLida: Icon,
    pub icoFalhou: Icon,
    pub lytFalhaPropria: Layout,
    pub btnApagarPropria: Button,
    pub btnReenviarPropria: Button,
    pub lblNaoEnviada: Label,
    pub lytEnvioPropria: Layout,
    pub lblEnvioPropria: Label,
    pub prgEnvioPropria: ProgressBar,
    pub pnlEstadoMensagens: Panel,
    pub lytAnteriores: Layout,
    pub pnlAnteriores: Panel,
    pub actAnteriores: ActivityIndicator,
    pub lblAnteriores: Label,
    pub btnAnteriores: Button,
    pub lytNovasMensagens: Layout,
    pub btnNovasMensagens: Button,
    pub lytIrAoFinal: Layout,
    pub btnIrAoFinal: Button,
    pub pnlCampo: Panel,
    pub lytAtividadeAcima: Layout,
    pub pnlChipAtividade: Panel,
    pub actChipGravando: ActivityIndicator,
    pub actChipDigitando: ActivityIndicator,
    pub lblChipAtividade: Label,
    pub bnrErroCampo: Banner,
    pub pnlRespondendoPostagem: Panel,
    pub rctBarraRespondendo: Rectangle,
    pub btnNaoResponderPostagem: Button,
    pub lytTextosRespondendo: Layout,
    pub lblRespondendoPostagem: Label,
    pub lblResumoRespondendo: Label,
    pub lytAnexosDoCampo: Layout,
    pub lstAnexosDoCampo: VirtualList,
    pub lytAnexoDoCampo: Layout,
    pub pnlAnexoDoCampo: Panel,
    pub lytMiniaturaAnexo: Layout,
    pub imgMiniaturaAnexo: Image,
    pub icoAnexoDoCampo: Icon,
    pub btnRemoverAnexo: Button,
    pub lytTextosAnexo: Layout,
    pub lblNomeAnexo: Label,
    pub lblTamanhoAnexo: Label,
    pub lytBarraCampo: Layout,
    pub memMensagem: Memo,
    pub lytEnviar: Layout,
    pub lytColunaAnexar: Layout,
    pub btnAnexar: Button,
    pub lytColunaEnviar: Layout,
    pub btnEnviar: Button,
    pub lytLinhaAtividade: Layout,
    pub anmPulsoAtividade: FloatAnimation,
    pub lytLinhaGravando: Layout,
    pub rctGravandoInicio: Rectangle,
    pub rctGravandoFim: Rectangle,
    pub rctGravandoMeio: Rectangle,
    pub lytLinhaDigitando: Layout,
    pub rctDigitandoInicio: Rectangle,
    pub rctDigitandoFim: Rectangle,
    pub rctDigitandoMeio: Rectangle,
    pub tmrAudio: Timer,
    pub data: super::chat_chat::Data,
}

/// Os componentes do frmChat sem o estado, para o código fora dos handlers
/// (`FrmChat::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmChatComponents {
    pub form: Form,
    pub dlgAnexos: OpenDialog,
    pub pnlCabecalho: Panel,
    pub btnPesquisar: Button,
    pub btnPastas: Button,
    pub btnParticipantes: Button,
    pub btnChamadaVideo: Button,
    pub btnChamadaVoz: Button,
    pub pnlAvatar: Panel,
    pub lytAvatarChat: Layout,
    pub lytTextos: Layout,
    pub lytLinhaTitulo: Layout,
    pub lblTitulo: Label,
    pub bdgBot: Badge,
    pub lytSubtitulo: Layout,
    pub actGravando: ActivityIndicator,
    pub actDigitando: ActivityIndicator,
    pub lblGravando: Label,
    pub lblDigitando: Label,
    pub lblNestaConversa: Label,
    pub lblSubtitulo: Label,
    pub pnlDivisorCabecalho: Panel,
    pub lytMensagens: Layout,
    pub bnrAvisoChat: Banner,
    pub lstMensagens: VirtualList,
    pub pnlMensagem: Panel,
    pub lytDia: Layout,
    pub pnlDia: Panel,
    pub lblDia: Label,
    pub lytUltimas: Layout,
    pub pnlTracoUltimas: Panel,
    pub pnlRotuloUltimas: Panel,
    pub lblUltimas: Label,
    pub lytVaoRemetente: Layout,
    pub lblRemetente: Label,
    pub pnlBolhaOutro: Panel,
    pub lytAudiosOutro: Layout,
    pub lytAudioOutro: Layout,
    pub lblNomeAudioOutro: Label,
    pub lytTocadorOutro: Layout,
    pub btnTocarOutro: Button,
    pub actBaixandoAudioOutro: ActivityIndicator,
    pub wavAudioOutro: Waveform,
    pub lytTempoAudioOutro: Layout,
    pub lblHoraAudioOutro: Label,
    pub lblTempoAudioOutro: Label,
    pub lytTranscricaoOutro: Layout,
    pub lblTranscricaoOutro: Label,
    pub lytTranscrevendoOutro: Layout,
    pub actTranscrevendoOutro: ActivityIndicator,
    pub lblTranscrevendoOutro: Label,
    pub btnTranscreverOutro: Button,
    pub lblErroTranscricaoOutro: Label,
    pub mdTextoOutro: Markdown,
    pub lblHoraOutro: Label,
    pub pnlEmojiOutro: Panel,
    pub lblEmojiOutro: Label,
    pub pnlHoraEmojiOutro: Panel,
    pub lblHoraEmojiOutro: Label,
    pub pnlOcultaOutro: Panel,
    pub lblReveladaOutro: Label,
    pub mdReveladaOutro: Markdown,
    pub lytOcultaOutro: Layout,
    pub icoOcultaOutro: Icon,
    pub lblOcultaOutro: Label,
    pub lblHoraOcultaOutro: Label,
    pub pnlChamadaOutro: Panel,
    pub lytCabecalhoChamadaOutro: Layout,
    pub pnlIconeChamadaOutro: Panel,
    pub icoChamadaOutro: Icon,
    pub lytTextosChamadaOutro: Layout,
    pub lblDetalheChamadaOutro: Label,
    pub lblTituloChamadaOutro: Label,
    pub lblParticipantesChamadaOutro: Label,
    pub lblHoraChamadaOutro: Label,
    pub lytPastasOutro: FlowLayout,
    pub pnlMarcaOutro1: Panel,
    pub pnlMarcaOutro2: Panel,
    pub pnlMarcaOutro3: Panel,
    pub pnlPostagem: Panel,
    pub lytCabecalhoPostagem: Layout,
    pub lytLinhaPostagem: Layout,
    pub icoPostagem: Icon,
    pub lblPostagem: Label,
    pub lblAutorPostagem: Label,
    pub lblTituloPostagem: Label,
    pub pnlDivisorPostagem: Panel,
    pub lytConteudoPostagem: Layout,
    pub mdTextoPostagem: Markdown,
    pub lblHoraPostagem: Label,
    pub pnlDivisorRespostas: Panel,
    pub pnlRespostasPostagem: Panel,
    pub lytContagemPostagem: Layout,
    pub btnVerTodasPostagem: Button,
    pub lblContagemPostagem: Label,
    pub pnlNovasPostagem: Panel,
    pub lblNovasPostagem: Label,
    pub lytRespostasPostagem: Layout,
    pub lytRespostaPostagem: Layout,
    pub lytCabecaResposta: Layout,
    pub lblNomeResposta: Label,
    pub lblHoraResposta: Label,
    pub icoEnviandoResposta: Icon,
    pub mdTextoResposta: Markdown,
    pub lblApagadaResposta: Label,
    pub lytFalhaResposta: Layout,
    pub lblNaoEnviadaResposta: Label,
    pub btnReenviarResposta: Button,
    pub btnApagarResposta: Button,
    pub lytAvatarResposta: Layout,
    pub btnResponderPostagem: Button,
    pub lytLinhaPropria: Layout,
    pub pnlBolhaPropria: Panel,
    pub lytAudiosPropria: Layout,
    pub lytAudioPropria: Layout,
    pub lblNomeAudioPropria: Label,
    pub lytTocadorPropria: Layout,
    pub btnTocarPropria: Button,
    pub actBaixandoAudioPropria: ActivityIndicator,
    pub wavAudioPropria: Waveform,
    pub lytTempoAudioPropria: Layout,
    pub lblHoraAudioPropria: Label,
    pub lblTempoAudioPropria: Label,
    pub lytTranscricaoPropria: Layout,
    pub lblTranscricaoPropria: Label,
    pub lytTranscrevendoPropria: Layout,
    pub actTranscrevendoPropria: ActivityIndicator,
    pub lblTranscrevendoPropria: Label,
    pub btnTranscreverPropria: Button,
    pub lblErroTranscricaoPropria: Label,
    pub mdTextoPropria: Markdown,
    pub lblHoraPropria: Label,
    pub pnlEmojiPropria: Panel,
    pub lblEmojiPropria: Label,
    pub pnlHoraEmojiPropria: Panel,
    pub lblHoraEmojiPropria: Label,
    pub pnlOcultaPropria: Panel,
    pub lblReveladaPropria: Label,
    pub mdReveladaPropria: Markdown,
    pub lytOcultaPropria: Layout,
    pub icoOcultaPropria: Icon,
    pub lblOcultaPropria: Label,
    pub lblHoraOcultaPropria: Label,
    pub pnlChamadaPropria: Panel,
    pub lytCabecalhoChamadaPropria: Layout,
    pub pnlIconeChamadaPropria: Panel,
    pub icoChamadaPropria: Icon,
    pub lytTextosChamadaPropria: Layout,
    pub lblDetalheChamadaPropria: Label,
    pub lblTituloChamadaPropria: Label,
    pub lblParticipantesChamadaPropria: Label,
    pub lblHoraChamadaPropria: Label,
    pub lytStatusPropria: Layout,
    pub lytPastasPropria: FlowLayout,
    pub pnlMarcaPropria1: Panel,
    pub pnlMarcaPropria2: Panel,
    pub pnlMarcaPropria3: Panel,
    pub icoEnviando: Icon,
    pub icoEnviada: Icon,
    pub icoEntregue: Icon,
    pub icoLida: Icon,
    pub icoFalhou: Icon,
    pub lytFalhaPropria: Layout,
    pub btnApagarPropria: Button,
    pub btnReenviarPropria: Button,
    pub lblNaoEnviada: Label,
    pub lytEnvioPropria: Layout,
    pub lblEnvioPropria: Label,
    pub prgEnvioPropria: ProgressBar,
    pub pnlEstadoMensagens: Panel,
    pub lytAnteriores: Layout,
    pub pnlAnteriores: Panel,
    pub actAnteriores: ActivityIndicator,
    pub lblAnteriores: Label,
    pub btnAnteriores: Button,
    pub lytNovasMensagens: Layout,
    pub btnNovasMensagens: Button,
    pub lytIrAoFinal: Layout,
    pub btnIrAoFinal: Button,
    pub pnlCampo: Panel,
    pub lytAtividadeAcima: Layout,
    pub pnlChipAtividade: Panel,
    pub actChipGravando: ActivityIndicator,
    pub actChipDigitando: ActivityIndicator,
    pub lblChipAtividade: Label,
    pub bnrErroCampo: Banner,
    pub pnlRespondendoPostagem: Panel,
    pub rctBarraRespondendo: Rectangle,
    pub btnNaoResponderPostagem: Button,
    pub lytTextosRespondendo: Layout,
    pub lblRespondendoPostagem: Label,
    pub lblResumoRespondendo: Label,
    pub lytAnexosDoCampo: Layout,
    pub lstAnexosDoCampo: VirtualList,
    pub lytAnexoDoCampo: Layout,
    pub pnlAnexoDoCampo: Panel,
    pub lytMiniaturaAnexo: Layout,
    pub imgMiniaturaAnexo: Image,
    pub icoAnexoDoCampo: Icon,
    pub btnRemoverAnexo: Button,
    pub lytTextosAnexo: Layout,
    pub lblNomeAnexo: Label,
    pub lblTamanhoAnexo: Label,
    pub lytBarraCampo: Layout,
    pub memMensagem: Memo,
    pub lytEnviar: Layout,
    pub lytColunaAnexar: Layout,
    pub btnAnexar: Button,
    pub lytColunaEnviar: Layout,
    pub btnEnviar: Button,
    pub lytLinhaAtividade: Layout,
    pub anmPulsoAtividade: FloatAnimation,
    pub lytLinhaGravando: Layout,
    pub rctGravandoInicio: Rectangle,
    pub rctGravandoFim: Rectangle,
    pub rctGravandoMeio: Rectangle,
    pub lytLinhaDigitando: Layout,
    pub rctDigitandoInicio: Rectangle,
    pub rctDigitandoFim: Rectangle,
    pub rctDigitandoMeio: Rectangle,
    pub tmrAudio: Timer,
}

impl std::ops::Deref for FrmChat {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmChat {
    /// Monta a instância de um frmChat recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            dlgAnexos: OpenDialog { id: handles::resolve(ui, root, "dlgAnexos", "OpenDialog", &mut problems) },
            pnlCabecalho: Panel { id: handles::resolve(ui, root, "pnlCabecalho", "Panel", &mut problems) },
            btnPesquisar: Button { id: handles::resolve(ui, root, "btnPesquisar", "Button", &mut problems) },
            btnPastas: Button { id: handles::resolve(ui, root, "btnPastas", "Button", &mut problems) },
            btnParticipantes: Button { id: handles::resolve(ui, root, "btnParticipantes", "Button", &mut problems) },
            btnChamadaVideo: Button { id: handles::resolve(ui, root, "btnChamadaVideo", "Button", &mut problems) },
            btnChamadaVoz: Button { id: handles::resolve(ui, root, "btnChamadaVoz", "Button", &mut problems) },
            pnlAvatar: Panel { id: handles::resolve(ui, root, "pnlAvatar", "Panel", &mut problems) },
            lytAvatarChat: Layout { id: handles::resolve(ui, root, "lytAvatarChat", "Layout", &mut problems) },
            lytTextos: Layout { id: handles::resolve(ui, root, "lytTextos", "Layout", &mut problems) },
            lytLinhaTitulo: Layout { id: handles::resolve(ui, root, "lytLinhaTitulo", "Layout", &mut problems) },
            lblTitulo: Label { id: handles::resolve(ui, root, "lblTitulo", "Label", &mut problems) },
            bdgBot: Badge { id: handles::resolve(ui, root, "bdgBot", "Badge", &mut problems) },
            lytSubtitulo: Layout { id: handles::resolve(ui, root, "lytSubtitulo", "Layout", &mut problems) },
            actGravando: ActivityIndicator { id: handles::resolve(ui, root, "actGravando", "ActivityIndicator", &mut problems) },
            actDigitando: ActivityIndicator { id: handles::resolve(ui, root, "actDigitando", "ActivityIndicator", &mut problems) },
            lblGravando: Label { id: handles::resolve(ui, root, "lblGravando", "Label", &mut problems) },
            lblDigitando: Label { id: handles::resolve(ui, root, "lblDigitando", "Label", &mut problems) },
            lblNestaConversa: Label { id: handles::resolve(ui, root, "lblNestaConversa", "Label", &mut problems) },
            lblSubtitulo: Label { id: handles::resolve(ui, root, "lblSubtitulo", "Label", &mut problems) },
            pnlDivisorCabecalho: Panel { id: handles::resolve(ui, root, "pnlDivisorCabecalho", "Panel", &mut problems) },
            lytMensagens: Layout { id: handles::resolve(ui, root, "lytMensagens", "Layout", &mut problems) },
            bnrAvisoChat: Banner { id: handles::resolve(ui, root, "bnrAvisoChat", "Banner", &mut problems) },
            lstMensagens: VirtualList { id: handles::resolve(ui, root, "lstMensagens", "VirtualList", &mut problems) },
            pnlMensagem: Panel { id: handles::resolve(ui, root, "pnlMensagem", "Panel", &mut problems) },
            lytDia: Layout { id: handles::resolve(ui, root, "lytDia", "Layout", &mut problems) },
            pnlDia: Panel { id: handles::resolve(ui, root, "pnlDia", "Panel", &mut problems) },
            lblDia: Label { id: handles::resolve(ui, root, "lblDia", "Label", &mut problems) },
            lytUltimas: Layout { id: handles::resolve(ui, root, "lytUltimas", "Layout", &mut problems) },
            pnlTracoUltimas: Panel { id: handles::resolve(ui, root, "pnlTracoUltimas", "Panel", &mut problems) },
            pnlRotuloUltimas: Panel { id: handles::resolve(ui, root, "pnlRotuloUltimas", "Panel", &mut problems) },
            lblUltimas: Label { id: handles::resolve(ui, root, "lblUltimas", "Label", &mut problems) },
            lytVaoRemetente: Layout { id: handles::resolve(ui, root, "lytVaoRemetente", "Layout", &mut problems) },
            lblRemetente: Label { id: handles::resolve(ui, root, "lblRemetente", "Label", &mut problems) },
            pnlBolhaOutro: Panel { id: handles::resolve(ui, root, "pnlBolhaOutro", "Panel", &mut problems) },
            lytAudiosOutro: Layout { id: handles::resolve(ui, root, "lytAudiosOutro", "Layout", &mut problems) },
            lytAudioOutro: Layout { id: handles::resolve(ui, root, "lytAudioOutro", "Layout", &mut problems) },
            lblNomeAudioOutro: Label { id: handles::resolve(ui, root, "lblNomeAudioOutro", "Label", &mut problems) },
            lytTocadorOutro: Layout { id: handles::resolve(ui, root, "lytTocadorOutro", "Layout", &mut problems) },
            btnTocarOutro: Button { id: handles::resolve(ui, root, "btnTocarOutro", "Button", &mut problems) },
            actBaixandoAudioOutro: ActivityIndicator { id: handles::resolve(ui, root, "actBaixandoAudioOutro", "ActivityIndicator", &mut problems) },
            wavAudioOutro: Waveform { id: handles::resolve(ui, root, "wavAudioOutro", "Waveform", &mut problems) },
            lytTempoAudioOutro: Layout { id: handles::resolve(ui, root, "lytTempoAudioOutro", "Layout", &mut problems) },
            lblHoraAudioOutro: Label { id: handles::resolve(ui, root, "lblHoraAudioOutro", "Label", &mut problems) },
            lblTempoAudioOutro: Label { id: handles::resolve(ui, root, "lblTempoAudioOutro", "Label", &mut problems) },
            lytTranscricaoOutro: Layout { id: handles::resolve(ui, root, "lytTranscricaoOutro", "Layout", &mut problems) },
            lblTranscricaoOutro: Label { id: handles::resolve(ui, root, "lblTranscricaoOutro", "Label", &mut problems) },
            lytTranscrevendoOutro: Layout { id: handles::resolve(ui, root, "lytTranscrevendoOutro", "Layout", &mut problems) },
            actTranscrevendoOutro: ActivityIndicator { id: handles::resolve(ui, root, "actTranscrevendoOutro", "ActivityIndicator", &mut problems) },
            lblTranscrevendoOutro: Label { id: handles::resolve(ui, root, "lblTranscrevendoOutro", "Label", &mut problems) },
            btnTranscreverOutro: Button { id: handles::resolve(ui, root, "btnTranscreverOutro", "Button", &mut problems) },
            lblErroTranscricaoOutro: Label { id: handles::resolve(ui, root, "lblErroTranscricaoOutro", "Label", &mut problems) },
            mdTextoOutro: Markdown { id: handles::resolve(ui, root, "mdTextoOutro", "Markdown", &mut problems) },
            lblHoraOutro: Label { id: handles::resolve(ui, root, "lblHoraOutro", "Label", &mut problems) },
            pnlEmojiOutro: Panel { id: handles::resolve(ui, root, "pnlEmojiOutro", "Panel", &mut problems) },
            lblEmojiOutro: Label { id: handles::resolve(ui, root, "lblEmojiOutro", "Label", &mut problems) },
            pnlHoraEmojiOutro: Panel { id: handles::resolve(ui, root, "pnlHoraEmojiOutro", "Panel", &mut problems) },
            lblHoraEmojiOutro: Label { id: handles::resolve(ui, root, "lblHoraEmojiOutro", "Label", &mut problems) },
            pnlOcultaOutro: Panel { id: handles::resolve(ui, root, "pnlOcultaOutro", "Panel", &mut problems) },
            lblReveladaOutro: Label { id: handles::resolve(ui, root, "lblReveladaOutro", "Label", &mut problems) },
            mdReveladaOutro: Markdown { id: handles::resolve(ui, root, "mdReveladaOutro", "Markdown", &mut problems) },
            lytOcultaOutro: Layout { id: handles::resolve(ui, root, "lytOcultaOutro", "Layout", &mut problems) },
            icoOcultaOutro: Icon { id: handles::resolve(ui, root, "icoOcultaOutro", "Icon", &mut problems) },
            lblOcultaOutro: Label { id: handles::resolve(ui, root, "lblOcultaOutro", "Label", &mut problems) },
            lblHoraOcultaOutro: Label { id: handles::resolve(ui, root, "lblHoraOcultaOutro", "Label", &mut problems) },
            pnlChamadaOutro: Panel { id: handles::resolve(ui, root, "pnlChamadaOutro", "Panel", &mut problems) },
            lytCabecalhoChamadaOutro: Layout { id: handles::resolve(ui, root, "lytCabecalhoChamadaOutro", "Layout", &mut problems) },
            pnlIconeChamadaOutro: Panel { id: handles::resolve(ui, root, "pnlIconeChamadaOutro", "Panel", &mut problems) },
            icoChamadaOutro: Icon { id: handles::resolve(ui, root, "icoChamadaOutro", "Icon", &mut problems) },
            lytTextosChamadaOutro: Layout { id: handles::resolve(ui, root, "lytTextosChamadaOutro", "Layout", &mut problems) },
            lblDetalheChamadaOutro: Label { id: handles::resolve(ui, root, "lblDetalheChamadaOutro", "Label", &mut problems) },
            lblTituloChamadaOutro: Label { id: handles::resolve(ui, root, "lblTituloChamadaOutro", "Label", &mut problems) },
            lblParticipantesChamadaOutro: Label { id: handles::resolve(ui, root, "lblParticipantesChamadaOutro", "Label", &mut problems) },
            lblHoraChamadaOutro: Label { id: handles::resolve(ui, root, "lblHoraChamadaOutro", "Label", &mut problems) },
            lytPastasOutro: FlowLayout { id: handles::resolve(ui, root, "lytPastasOutro", "FlowLayout", &mut problems) },
            pnlMarcaOutro1: Panel { id: handles::resolve(ui, root, "pnlMarcaOutro1", "Panel", &mut problems) },
            pnlMarcaOutro2: Panel { id: handles::resolve(ui, root, "pnlMarcaOutro2", "Panel", &mut problems) },
            pnlMarcaOutro3: Panel { id: handles::resolve(ui, root, "pnlMarcaOutro3", "Panel", &mut problems) },
            pnlPostagem: Panel { id: handles::resolve(ui, root, "pnlPostagem", "Panel", &mut problems) },
            lytCabecalhoPostagem: Layout { id: handles::resolve(ui, root, "lytCabecalhoPostagem", "Layout", &mut problems) },
            lytLinhaPostagem: Layout { id: handles::resolve(ui, root, "lytLinhaPostagem", "Layout", &mut problems) },
            icoPostagem: Icon { id: handles::resolve(ui, root, "icoPostagem", "Icon", &mut problems) },
            lblPostagem: Label { id: handles::resolve(ui, root, "lblPostagem", "Label", &mut problems) },
            lblAutorPostagem: Label { id: handles::resolve(ui, root, "lblAutorPostagem", "Label", &mut problems) },
            lblTituloPostagem: Label { id: handles::resolve(ui, root, "lblTituloPostagem", "Label", &mut problems) },
            pnlDivisorPostagem: Panel { id: handles::resolve(ui, root, "pnlDivisorPostagem", "Panel", &mut problems) },
            lytConteudoPostagem: Layout { id: handles::resolve(ui, root, "lytConteudoPostagem", "Layout", &mut problems) },
            mdTextoPostagem: Markdown { id: handles::resolve(ui, root, "mdTextoPostagem", "Markdown", &mut problems) },
            lblHoraPostagem: Label { id: handles::resolve(ui, root, "lblHoraPostagem", "Label", &mut problems) },
            pnlDivisorRespostas: Panel { id: handles::resolve(ui, root, "pnlDivisorRespostas", "Panel", &mut problems) },
            pnlRespostasPostagem: Panel { id: handles::resolve(ui, root, "pnlRespostasPostagem", "Panel", &mut problems) },
            lytContagemPostagem: Layout { id: handles::resolve(ui, root, "lytContagemPostagem", "Layout", &mut problems) },
            btnVerTodasPostagem: Button { id: handles::resolve(ui, root, "btnVerTodasPostagem", "Button", &mut problems) },
            lblContagemPostagem: Label { id: handles::resolve(ui, root, "lblContagemPostagem", "Label", &mut problems) },
            pnlNovasPostagem: Panel { id: handles::resolve(ui, root, "pnlNovasPostagem", "Panel", &mut problems) },
            lblNovasPostagem: Label { id: handles::resolve(ui, root, "lblNovasPostagem", "Label", &mut problems) },
            lytRespostasPostagem: Layout { id: handles::resolve(ui, root, "lytRespostasPostagem", "Layout", &mut problems) },
            lytRespostaPostagem: Layout { id: handles::resolve(ui, root, "lytRespostaPostagem", "Layout", &mut problems) },
            lytCabecaResposta: Layout { id: handles::resolve(ui, root, "lytCabecaResposta", "Layout", &mut problems) },
            lblNomeResposta: Label { id: handles::resolve(ui, root, "lblNomeResposta", "Label", &mut problems) },
            lblHoraResposta: Label { id: handles::resolve(ui, root, "lblHoraResposta", "Label", &mut problems) },
            icoEnviandoResposta: Icon { id: handles::resolve(ui, root, "icoEnviandoResposta", "Icon", &mut problems) },
            mdTextoResposta: Markdown { id: handles::resolve(ui, root, "mdTextoResposta", "Markdown", &mut problems) },
            lblApagadaResposta: Label { id: handles::resolve(ui, root, "lblApagadaResposta", "Label", &mut problems) },
            lytFalhaResposta: Layout { id: handles::resolve(ui, root, "lytFalhaResposta", "Layout", &mut problems) },
            lblNaoEnviadaResposta: Label { id: handles::resolve(ui, root, "lblNaoEnviadaResposta", "Label", &mut problems) },
            btnReenviarResposta: Button { id: handles::resolve(ui, root, "btnReenviarResposta", "Button", &mut problems) },
            btnApagarResposta: Button { id: handles::resolve(ui, root, "btnApagarResposta", "Button", &mut problems) },
            lytAvatarResposta: Layout { id: handles::resolve(ui, root, "lytAvatarResposta", "Layout", &mut problems) },
            btnResponderPostagem: Button { id: handles::resolve(ui, root, "btnResponderPostagem", "Button", &mut problems) },
            lytLinhaPropria: Layout { id: handles::resolve(ui, root, "lytLinhaPropria", "Layout", &mut problems) },
            pnlBolhaPropria: Panel { id: handles::resolve(ui, root, "pnlBolhaPropria", "Panel", &mut problems) },
            lytAudiosPropria: Layout { id: handles::resolve(ui, root, "lytAudiosPropria", "Layout", &mut problems) },
            lytAudioPropria: Layout { id: handles::resolve(ui, root, "lytAudioPropria", "Layout", &mut problems) },
            lblNomeAudioPropria: Label { id: handles::resolve(ui, root, "lblNomeAudioPropria", "Label", &mut problems) },
            lytTocadorPropria: Layout { id: handles::resolve(ui, root, "lytTocadorPropria", "Layout", &mut problems) },
            btnTocarPropria: Button { id: handles::resolve(ui, root, "btnTocarPropria", "Button", &mut problems) },
            actBaixandoAudioPropria: ActivityIndicator { id: handles::resolve(ui, root, "actBaixandoAudioPropria", "ActivityIndicator", &mut problems) },
            wavAudioPropria: Waveform { id: handles::resolve(ui, root, "wavAudioPropria", "Waveform", &mut problems) },
            lytTempoAudioPropria: Layout { id: handles::resolve(ui, root, "lytTempoAudioPropria", "Layout", &mut problems) },
            lblHoraAudioPropria: Label { id: handles::resolve(ui, root, "lblHoraAudioPropria", "Label", &mut problems) },
            lblTempoAudioPropria: Label { id: handles::resolve(ui, root, "lblTempoAudioPropria", "Label", &mut problems) },
            lytTranscricaoPropria: Layout { id: handles::resolve(ui, root, "lytTranscricaoPropria", "Layout", &mut problems) },
            lblTranscricaoPropria: Label { id: handles::resolve(ui, root, "lblTranscricaoPropria", "Label", &mut problems) },
            lytTranscrevendoPropria: Layout { id: handles::resolve(ui, root, "lytTranscrevendoPropria", "Layout", &mut problems) },
            actTranscrevendoPropria: ActivityIndicator { id: handles::resolve(ui, root, "actTranscrevendoPropria", "ActivityIndicator", &mut problems) },
            lblTranscrevendoPropria: Label { id: handles::resolve(ui, root, "lblTranscrevendoPropria", "Label", &mut problems) },
            btnTranscreverPropria: Button { id: handles::resolve(ui, root, "btnTranscreverPropria", "Button", &mut problems) },
            lblErroTranscricaoPropria: Label { id: handles::resolve(ui, root, "lblErroTranscricaoPropria", "Label", &mut problems) },
            mdTextoPropria: Markdown { id: handles::resolve(ui, root, "mdTextoPropria", "Markdown", &mut problems) },
            lblHoraPropria: Label { id: handles::resolve(ui, root, "lblHoraPropria", "Label", &mut problems) },
            pnlEmojiPropria: Panel { id: handles::resolve(ui, root, "pnlEmojiPropria", "Panel", &mut problems) },
            lblEmojiPropria: Label { id: handles::resolve(ui, root, "lblEmojiPropria", "Label", &mut problems) },
            pnlHoraEmojiPropria: Panel { id: handles::resolve(ui, root, "pnlHoraEmojiPropria", "Panel", &mut problems) },
            lblHoraEmojiPropria: Label { id: handles::resolve(ui, root, "lblHoraEmojiPropria", "Label", &mut problems) },
            pnlOcultaPropria: Panel { id: handles::resolve(ui, root, "pnlOcultaPropria", "Panel", &mut problems) },
            lblReveladaPropria: Label { id: handles::resolve(ui, root, "lblReveladaPropria", "Label", &mut problems) },
            mdReveladaPropria: Markdown { id: handles::resolve(ui, root, "mdReveladaPropria", "Markdown", &mut problems) },
            lytOcultaPropria: Layout { id: handles::resolve(ui, root, "lytOcultaPropria", "Layout", &mut problems) },
            icoOcultaPropria: Icon { id: handles::resolve(ui, root, "icoOcultaPropria", "Icon", &mut problems) },
            lblOcultaPropria: Label { id: handles::resolve(ui, root, "lblOcultaPropria", "Label", &mut problems) },
            lblHoraOcultaPropria: Label { id: handles::resolve(ui, root, "lblHoraOcultaPropria", "Label", &mut problems) },
            pnlChamadaPropria: Panel { id: handles::resolve(ui, root, "pnlChamadaPropria", "Panel", &mut problems) },
            lytCabecalhoChamadaPropria: Layout { id: handles::resolve(ui, root, "lytCabecalhoChamadaPropria", "Layout", &mut problems) },
            pnlIconeChamadaPropria: Panel { id: handles::resolve(ui, root, "pnlIconeChamadaPropria", "Panel", &mut problems) },
            icoChamadaPropria: Icon { id: handles::resolve(ui, root, "icoChamadaPropria", "Icon", &mut problems) },
            lytTextosChamadaPropria: Layout { id: handles::resolve(ui, root, "lytTextosChamadaPropria", "Layout", &mut problems) },
            lblDetalheChamadaPropria: Label { id: handles::resolve(ui, root, "lblDetalheChamadaPropria", "Label", &mut problems) },
            lblTituloChamadaPropria: Label { id: handles::resolve(ui, root, "lblTituloChamadaPropria", "Label", &mut problems) },
            lblParticipantesChamadaPropria: Label { id: handles::resolve(ui, root, "lblParticipantesChamadaPropria", "Label", &mut problems) },
            lblHoraChamadaPropria: Label { id: handles::resolve(ui, root, "lblHoraChamadaPropria", "Label", &mut problems) },
            lytStatusPropria: Layout { id: handles::resolve(ui, root, "lytStatusPropria", "Layout", &mut problems) },
            lytPastasPropria: FlowLayout { id: handles::resolve(ui, root, "lytPastasPropria", "FlowLayout", &mut problems) },
            pnlMarcaPropria1: Panel { id: handles::resolve(ui, root, "pnlMarcaPropria1", "Panel", &mut problems) },
            pnlMarcaPropria2: Panel { id: handles::resolve(ui, root, "pnlMarcaPropria2", "Panel", &mut problems) },
            pnlMarcaPropria3: Panel { id: handles::resolve(ui, root, "pnlMarcaPropria3", "Panel", &mut problems) },
            icoEnviando: Icon { id: handles::resolve(ui, root, "icoEnviando", "Icon", &mut problems) },
            icoEnviada: Icon { id: handles::resolve(ui, root, "icoEnviada", "Icon", &mut problems) },
            icoEntregue: Icon { id: handles::resolve(ui, root, "icoEntregue", "Icon", &mut problems) },
            icoLida: Icon { id: handles::resolve(ui, root, "icoLida", "Icon", &mut problems) },
            icoFalhou: Icon { id: handles::resolve(ui, root, "icoFalhou", "Icon", &mut problems) },
            lytFalhaPropria: Layout { id: handles::resolve(ui, root, "lytFalhaPropria", "Layout", &mut problems) },
            btnApagarPropria: Button { id: handles::resolve(ui, root, "btnApagarPropria", "Button", &mut problems) },
            btnReenviarPropria: Button { id: handles::resolve(ui, root, "btnReenviarPropria", "Button", &mut problems) },
            lblNaoEnviada: Label { id: handles::resolve(ui, root, "lblNaoEnviada", "Label", &mut problems) },
            lytEnvioPropria: Layout { id: handles::resolve(ui, root, "lytEnvioPropria", "Layout", &mut problems) },
            lblEnvioPropria: Label { id: handles::resolve(ui, root, "lblEnvioPropria", "Label", &mut problems) },
            prgEnvioPropria: ProgressBar { id: handles::resolve(ui, root, "prgEnvioPropria", "ProgressBar", &mut problems) },
            pnlEstadoMensagens: Panel { id: handles::resolve(ui, root, "pnlEstadoMensagens", "Panel", &mut problems) },
            lytAnteriores: Layout { id: handles::resolve(ui, root, "lytAnteriores", "Layout", &mut problems) },
            pnlAnteriores: Panel { id: handles::resolve(ui, root, "pnlAnteriores", "Panel", &mut problems) },
            actAnteriores: ActivityIndicator { id: handles::resolve(ui, root, "actAnteriores", "ActivityIndicator", &mut problems) },
            lblAnteriores: Label { id: handles::resolve(ui, root, "lblAnteriores", "Label", &mut problems) },
            btnAnteriores: Button { id: handles::resolve(ui, root, "btnAnteriores", "Button", &mut problems) },
            lytNovasMensagens: Layout { id: handles::resolve(ui, root, "lytNovasMensagens", "Layout", &mut problems) },
            btnNovasMensagens: Button { id: handles::resolve(ui, root, "btnNovasMensagens", "Button", &mut problems) },
            lytIrAoFinal: Layout { id: handles::resolve(ui, root, "lytIrAoFinal", "Layout", &mut problems) },
            btnIrAoFinal: Button { id: handles::resolve(ui, root, "btnIrAoFinal", "Button", &mut problems) },
            pnlCampo: Panel { id: handles::resolve(ui, root, "pnlCampo", "Panel", &mut problems) },
            lytAtividadeAcima: Layout { id: handles::resolve(ui, root, "lytAtividadeAcima", "Layout", &mut problems) },
            pnlChipAtividade: Panel { id: handles::resolve(ui, root, "pnlChipAtividade", "Panel", &mut problems) },
            actChipGravando: ActivityIndicator { id: handles::resolve(ui, root, "actChipGravando", "ActivityIndicator", &mut problems) },
            actChipDigitando: ActivityIndicator { id: handles::resolve(ui, root, "actChipDigitando", "ActivityIndicator", &mut problems) },
            lblChipAtividade: Label { id: handles::resolve(ui, root, "lblChipAtividade", "Label", &mut problems) },
            bnrErroCampo: Banner { id: handles::resolve(ui, root, "bnrErroCampo", "Banner", &mut problems) },
            pnlRespondendoPostagem: Panel { id: handles::resolve(ui, root, "pnlRespondendoPostagem", "Panel", &mut problems) },
            rctBarraRespondendo: Rectangle { id: handles::resolve(ui, root, "rctBarraRespondendo", "Rectangle", &mut problems) },
            btnNaoResponderPostagem: Button { id: handles::resolve(ui, root, "btnNaoResponderPostagem", "Button", &mut problems) },
            lytTextosRespondendo: Layout { id: handles::resolve(ui, root, "lytTextosRespondendo", "Layout", &mut problems) },
            lblRespondendoPostagem: Label { id: handles::resolve(ui, root, "lblRespondendoPostagem", "Label", &mut problems) },
            lblResumoRespondendo: Label { id: handles::resolve(ui, root, "lblResumoRespondendo", "Label", &mut problems) },
            lytAnexosDoCampo: Layout { id: handles::resolve(ui, root, "lytAnexosDoCampo", "Layout", &mut problems) },
            lstAnexosDoCampo: VirtualList { id: handles::resolve(ui, root, "lstAnexosDoCampo", "VirtualList", &mut problems) },
            lytAnexoDoCampo: Layout { id: handles::resolve(ui, root, "lytAnexoDoCampo", "Layout", &mut problems) },
            pnlAnexoDoCampo: Panel { id: handles::resolve(ui, root, "pnlAnexoDoCampo", "Panel", &mut problems) },
            lytMiniaturaAnexo: Layout { id: handles::resolve(ui, root, "lytMiniaturaAnexo", "Layout", &mut problems) },
            imgMiniaturaAnexo: Image { id: handles::resolve(ui, root, "imgMiniaturaAnexo", "Image", &mut problems) },
            icoAnexoDoCampo: Icon { id: handles::resolve(ui, root, "icoAnexoDoCampo", "Icon", &mut problems) },
            btnRemoverAnexo: Button { id: handles::resolve(ui, root, "btnRemoverAnexo", "Button", &mut problems) },
            lytTextosAnexo: Layout { id: handles::resolve(ui, root, "lytTextosAnexo", "Layout", &mut problems) },
            lblNomeAnexo: Label { id: handles::resolve(ui, root, "lblNomeAnexo", "Label", &mut problems) },
            lblTamanhoAnexo: Label { id: handles::resolve(ui, root, "lblTamanhoAnexo", "Label", &mut problems) },
            lytBarraCampo: Layout { id: handles::resolve(ui, root, "lytBarraCampo", "Layout", &mut problems) },
            memMensagem: Memo { id: handles::resolve(ui, root, "memMensagem", "Memo", &mut problems) },
            lytEnviar: Layout { id: handles::resolve(ui, root, "lytEnviar", "Layout", &mut problems) },
            lytColunaAnexar: Layout { id: handles::resolve(ui, root, "lytColunaAnexar", "Layout", &mut problems) },
            btnAnexar: Button { id: handles::resolve(ui, root, "btnAnexar", "Button", &mut problems) },
            lytColunaEnviar: Layout { id: handles::resolve(ui, root, "lytColunaEnviar", "Layout", &mut problems) },
            btnEnviar: Button { id: handles::resolve(ui, root, "btnEnviar", "Button", &mut problems) },
            lytLinhaAtividade: Layout { id: handles::resolve(ui, root, "lytLinhaAtividade", "Layout", &mut problems) },
            anmPulsoAtividade: FloatAnimation { id: handles::resolve(ui, root, "anmPulsoAtividade", "FloatAnimation", &mut problems) },
            lytLinhaGravando: Layout { id: handles::resolve(ui, root, "lytLinhaGravando", "Layout", &mut problems) },
            rctGravandoInicio: Rectangle { id: handles::resolve(ui, root, "rctGravandoInicio", "Rectangle", &mut problems) },
            rctGravandoFim: Rectangle { id: handles::resolve(ui, root, "rctGravandoFim", "Rectangle", &mut problems) },
            rctGravandoMeio: Rectangle { id: handles::resolve(ui, root, "rctGravandoMeio", "Rectangle", &mut problems) },
            lytLinhaDigitando: Layout { id: handles::resolve(ui, root, "lytLinhaDigitando", "Layout", &mut problems) },
            rctDigitandoInicio: Rectangle { id: handles::resolve(ui, root, "rctDigitandoInicio", "Rectangle", &mut problems) },
            rctDigitandoFim: Rectangle { id: handles::resolve(ui, root, "rctDigitandoFim", "Rectangle", &mut problems) },
            rctDigitandoMeio: Rectangle { id: handles::resolve(ui, root, "rctDigitandoMeio", "Rectangle", &mut problems) },
            tmrAudio: Timer { id: handles::resolve(ui, root, "tmrAudio", "Timer", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmChat não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmChatComponents {
            form: instance.form,
            dlgAnexos: instance.dlgAnexos,
            pnlCabecalho: instance.pnlCabecalho,
            btnPesquisar: instance.btnPesquisar,
            btnPastas: instance.btnPastas,
            btnParticipantes: instance.btnParticipantes,
            btnChamadaVideo: instance.btnChamadaVideo,
            btnChamadaVoz: instance.btnChamadaVoz,
            pnlAvatar: instance.pnlAvatar,
            lytAvatarChat: instance.lytAvatarChat,
            lytTextos: instance.lytTextos,
            lytLinhaTitulo: instance.lytLinhaTitulo,
            lblTitulo: instance.lblTitulo,
            bdgBot: instance.bdgBot,
            lytSubtitulo: instance.lytSubtitulo,
            actGravando: instance.actGravando,
            actDigitando: instance.actDigitando,
            lblGravando: instance.lblGravando,
            lblDigitando: instance.lblDigitando,
            lblNestaConversa: instance.lblNestaConversa,
            lblSubtitulo: instance.lblSubtitulo,
            pnlDivisorCabecalho: instance.pnlDivisorCabecalho,
            lytMensagens: instance.lytMensagens,
            bnrAvisoChat: instance.bnrAvisoChat,
            lstMensagens: instance.lstMensagens,
            pnlMensagem: instance.pnlMensagem,
            lytDia: instance.lytDia,
            pnlDia: instance.pnlDia,
            lblDia: instance.lblDia,
            lytUltimas: instance.lytUltimas,
            pnlTracoUltimas: instance.pnlTracoUltimas,
            pnlRotuloUltimas: instance.pnlRotuloUltimas,
            lblUltimas: instance.lblUltimas,
            lytVaoRemetente: instance.lytVaoRemetente,
            lblRemetente: instance.lblRemetente,
            pnlBolhaOutro: instance.pnlBolhaOutro,
            lytAudiosOutro: instance.lytAudiosOutro,
            lytAudioOutro: instance.lytAudioOutro,
            lblNomeAudioOutro: instance.lblNomeAudioOutro,
            lytTocadorOutro: instance.lytTocadorOutro,
            btnTocarOutro: instance.btnTocarOutro,
            actBaixandoAudioOutro: instance.actBaixandoAudioOutro,
            wavAudioOutro: instance.wavAudioOutro,
            lytTempoAudioOutro: instance.lytTempoAudioOutro,
            lblHoraAudioOutro: instance.lblHoraAudioOutro,
            lblTempoAudioOutro: instance.lblTempoAudioOutro,
            lytTranscricaoOutro: instance.lytTranscricaoOutro,
            lblTranscricaoOutro: instance.lblTranscricaoOutro,
            lytTranscrevendoOutro: instance.lytTranscrevendoOutro,
            actTranscrevendoOutro: instance.actTranscrevendoOutro,
            lblTranscrevendoOutro: instance.lblTranscrevendoOutro,
            btnTranscreverOutro: instance.btnTranscreverOutro,
            lblErroTranscricaoOutro: instance.lblErroTranscricaoOutro,
            mdTextoOutro: instance.mdTextoOutro,
            lblHoraOutro: instance.lblHoraOutro,
            pnlEmojiOutro: instance.pnlEmojiOutro,
            lblEmojiOutro: instance.lblEmojiOutro,
            pnlHoraEmojiOutro: instance.pnlHoraEmojiOutro,
            lblHoraEmojiOutro: instance.lblHoraEmojiOutro,
            pnlOcultaOutro: instance.pnlOcultaOutro,
            lblReveladaOutro: instance.lblReveladaOutro,
            mdReveladaOutro: instance.mdReveladaOutro,
            lytOcultaOutro: instance.lytOcultaOutro,
            icoOcultaOutro: instance.icoOcultaOutro,
            lblOcultaOutro: instance.lblOcultaOutro,
            lblHoraOcultaOutro: instance.lblHoraOcultaOutro,
            pnlChamadaOutro: instance.pnlChamadaOutro,
            lytCabecalhoChamadaOutro: instance.lytCabecalhoChamadaOutro,
            pnlIconeChamadaOutro: instance.pnlIconeChamadaOutro,
            icoChamadaOutro: instance.icoChamadaOutro,
            lytTextosChamadaOutro: instance.lytTextosChamadaOutro,
            lblDetalheChamadaOutro: instance.lblDetalheChamadaOutro,
            lblTituloChamadaOutro: instance.lblTituloChamadaOutro,
            lblParticipantesChamadaOutro: instance.lblParticipantesChamadaOutro,
            lblHoraChamadaOutro: instance.lblHoraChamadaOutro,
            lytPastasOutro: instance.lytPastasOutro,
            pnlMarcaOutro1: instance.pnlMarcaOutro1,
            pnlMarcaOutro2: instance.pnlMarcaOutro2,
            pnlMarcaOutro3: instance.pnlMarcaOutro3,
            pnlPostagem: instance.pnlPostagem,
            lytCabecalhoPostagem: instance.lytCabecalhoPostagem,
            lytLinhaPostagem: instance.lytLinhaPostagem,
            icoPostagem: instance.icoPostagem,
            lblPostagem: instance.lblPostagem,
            lblAutorPostagem: instance.lblAutorPostagem,
            lblTituloPostagem: instance.lblTituloPostagem,
            pnlDivisorPostagem: instance.pnlDivisorPostagem,
            lytConteudoPostagem: instance.lytConteudoPostagem,
            mdTextoPostagem: instance.mdTextoPostagem,
            lblHoraPostagem: instance.lblHoraPostagem,
            pnlDivisorRespostas: instance.pnlDivisorRespostas,
            pnlRespostasPostagem: instance.pnlRespostasPostagem,
            lytContagemPostagem: instance.lytContagemPostagem,
            btnVerTodasPostagem: instance.btnVerTodasPostagem,
            lblContagemPostagem: instance.lblContagemPostagem,
            pnlNovasPostagem: instance.pnlNovasPostagem,
            lblNovasPostagem: instance.lblNovasPostagem,
            lytRespostasPostagem: instance.lytRespostasPostagem,
            lytRespostaPostagem: instance.lytRespostaPostagem,
            lytCabecaResposta: instance.lytCabecaResposta,
            lblNomeResposta: instance.lblNomeResposta,
            lblHoraResposta: instance.lblHoraResposta,
            icoEnviandoResposta: instance.icoEnviandoResposta,
            mdTextoResposta: instance.mdTextoResposta,
            lblApagadaResposta: instance.lblApagadaResposta,
            lytFalhaResposta: instance.lytFalhaResposta,
            lblNaoEnviadaResposta: instance.lblNaoEnviadaResposta,
            btnReenviarResposta: instance.btnReenviarResposta,
            btnApagarResposta: instance.btnApagarResposta,
            lytAvatarResposta: instance.lytAvatarResposta,
            btnResponderPostagem: instance.btnResponderPostagem,
            lytLinhaPropria: instance.lytLinhaPropria,
            pnlBolhaPropria: instance.pnlBolhaPropria,
            lytAudiosPropria: instance.lytAudiosPropria,
            lytAudioPropria: instance.lytAudioPropria,
            lblNomeAudioPropria: instance.lblNomeAudioPropria,
            lytTocadorPropria: instance.lytTocadorPropria,
            btnTocarPropria: instance.btnTocarPropria,
            actBaixandoAudioPropria: instance.actBaixandoAudioPropria,
            wavAudioPropria: instance.wavAudioPropria,
            lytTempoAudioPropria: instance.lytTempoAudioPropria,
            lblHoraAudioPropria: instance.lblHoraAudioPropria,
            lblTempoAudioPropria: instance.lblTempoAudioPropria,
            lytTranscricaoPropria: instance.lytTranscricaoPropria,
            lblTranscricaoPropria: instance.lblTranscricaoPropria,
            lytTranscrevendoPropria: instance.lytTranscrevendoPropria,
            actTranscrevendoPropria: instance.actTranscrevendoPropria,
            lblTranscrevendoPropria: instance.lblTranscrevendoPropria,
            btnTranscreverPropria: instance.btnTranscreverPropria,
            lblErroTranscricaoPropria: instance.lblErroTranscricaoPropria,
            mdTextoPropria: instance.mdTextoPropria,
            lblHoraPropria: instance.lblHoraPropria,
            pnlEmojiPropria: instance.pnlEmojiPropria,
            lblEmojiPropria: instance.lblEmojiPropria,
            pnlHoraEmojiPropria: instance.pnlHoraEmojiPropria,
            lblHoraEmojiPropria: instance.lblHoraEmojiPropria,
            pnlOcultaPropria: instance.pnlOcultaPropria,
            lblReveladaPropria: instance.lblReveladaPropria,
            mdReveladaPropria: instance.mdReveladaPropria,
            lytOcultaPropria: instance.lytOcultaPropria,
            icoOcultaPropria: instance.icoOcultaPropria,
            lblOcultaPropria: instance.lblOcultaPropria,
            lblHoraOcultaPropria: instance.lblHoraOcultaPropria,
            pnlChamadaPropria: instance.pnlChamadaPropria,
            lytCabecalhoChamadaPropria: instance.lytCabecalhoChamadaPropria,
            pnlIconeChamadaPropria: instance.pnlIconeChamadaPropria,
            icoChamadaPropria: instance.icoChamadaPropria,
            lytTextosChamadaPropria: instance.lytTextosChamadaPropria,
            lblDetalheChamadaPropria: instance.lblDetalheChamadaPropria,
            lblTituloChamadaPropria: instance.lblTituloChamadaPropria,
            lblParticipantesChamadaPropria: instance.lblParticipantesChamadaPropria,
            lblHoraChamadaPropria: instance.lblHoraChamadaPropria,
            lytStatusPropria: instance.lytStatusPropria,
            lytPastasPropria: instance.lytPastasPropria,
            pnlMarcaPropria1: instance.pnlMarcaPropria1,
            pnlMarcaPropria2: instance.pnlMarcaPropria2,
            pnlMarcaPropria3: instance.pnlMarcaPropria3,
            icoEnviando: instance.icoEnviando,
            icoEnviada: instance.icoEnviada,
            icoEntregue: instance.icoEntregue,
            icoLida: instance.icoLida,
            icoFalhou: instance.icoFalhou,
            lytFalhaPropria: instance.lytFalhaPropria,
            btnApagarPropria: instance.btnApagarPropria,
            btnReenviarPropria: instance.btnReenviarPropria,
            lblNaoEnviada: instance.lblNaoEnviada,
            lytEnvioPropria: instance.lytEnvioPropria,
            lblEnvioPropria: instance.lblEnvioPropria,
            prgEnvioPropria: instance.prgEnvioPropria,
            pnlEstadoMensagens: instance.pnlEstadoMensagens,
            lytAnteriores: instance.lytAnteriores,
            pnlAnteriores: instance.pnlAnteriores,
            actAnteriores: instance.actAnteriores,
            lblAnteriores: instance.lblAnteriores,
            btnAnteriores: instance.btnAnteriores,
            lytNovasMensagens: instance.lytNovasMensagens,
            btnNovasMensagens: instance.btnNovasMensagens,
            lytIrAoFinal: instance.lytIrAoFinal,
            btnIrAoFinal: instance.btnIrAoFinal,
            pnlCampo: instance.pnlCampo,
            lytAtividadeAcima: instance.lytAtividadeAcima,
            pnlChipAtividade: instance.pnlChipAtividade,
            actChipGravando: instance.actChipGravando,
            actChipDigitando: instance.actChipDigitando,
            lblChipAtividade: instance.lblChipAtividade,
            bnrErroCampo: instance.bnrErroCampo,
            pnlRespondendoPostagem: instance.pnlRespondendoPostagem,
            rctBarraRespondendo: instance.rctBarraRespondendo,
            btnNaoResponderPostagem: instance.btnNaoResponderPostagem,
            lytTextosRespondendo: instance.lytTextosRespondendo,
            lblRespondendoPostagem: instance.lblRespondendoPostagem,
            lblResumoRespondendo: instance.lblResumoRespondendo,
            lytAnexosDoCampo: instance.lytAnexosDoCampo,
            lstAnexosDoCampo: instance.lstAnexosDoCampo,
            lytAnexoDoCampo: instance.lytAnexoDoCampo,
            pnlAnexoDoCampo: instance.pnlAnexoDoCampo,
            lytMiniaturaAnexo: instance.lytMiniaturaAnexo,
            imgMiniaturaAnexo: instance.imgMiniaturaAnexo,
            icoAnexoDoCampo: instance.icoAnexoDoCampo,
            btnRemoverAnexo: instance.btnRemoverAnexo,
            lytTextosAnexo: instance.lytTextosAnexo,
            lblNomeAnexo: instance.lblNomeAnexo,
            lblTamanhoAnexo: instance.lblTamanhoAnexo,
            lytBarraCampo: instance.lytBarraCampo,
            memMensagem: instance.memMensagem,
            lytEnviar: instance.lytEnviar,
            lytColunaAnexar: instance.lytColunaAnexar,
            btnAnexar: instance.btnAnexar,
            lytColunaEnviar: instance.lytColunaEnviar,
            btnEnviar: instance.btnEnviar,
            lytLinhaAtividade: instance.lytLinhaAtividade,
            anmPulsoAtividade: instance.anmPulsoAtividade,
            lytLinhaGravando: instance.lytLinhaGravando,
            rctGravandoInicio: instance.rctGravandoInicio,
            rctGravandoFim: instance.rctGravandoFim,
            rctGravandoMeio: instance.rctGravandoMeio,
            lytLinhaDigitando: instance.lytLinhaDigitando,
            rctDigitandoInicio: instance.rctDigitandoInicio,
            rctDigitandoFim: instance.rctDigitandoFim,
            rctDigitandoMeio: instance.rctDigitandoMeio,
            tmrAudio: instance.tmrAudio,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmChat aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`.
    pub fn components(ui: &Ui) -> Option<FrmChatComponents> {
        ui.form_components(ui.find_path("frmChat")?)
    }

    /// Cria o frmChat (ou devolve o que já está criado, como o `CreateForm`); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmChat")
    }

    /// Cria mais um frmChat dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmChat`, `frmChat2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmChatComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmChat")?;
        let name = ui.free_name_in(parent, "frmChat");
        if let Err(e) = ui.set_name(root, &name).and_then(|_| ui.set_parent(root, Some(parent))) {
            ui.free(root);
            return Err(e);
        }
        // Como o componente Frame: sem `fill` próprio, transparente (G05).
        if matches!(ui.get_prop(root, "fill"), Ok(aylis::prelude::PropValue::Null)) {
            let _ = ui.set_prop(root, "fill", aylis::prelude::Color::TRANSPARENT);
        }
        ui.form_components(root).ok_or(aylis::prelude::Error::InvalidId)
    }

    /// Os componentes de uma instância do frmChat (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmChatComponents> {
        ui.form_components(root)
    }

    /// O frmChat aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    pub fn get(ui: &Ui) -> Option<&FrmChat> {
        ui.form_instance(ui.find_path("frmChat")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmChat> {
        let form = ui.find_path("frmChat")?;
        ui.form_instance_mut(form)
    }

    /// O ActivityIndicator deste form com o nome (`None` se não há um ActivityIndicator com ele).
    pub fn find_activity_indicator(&self, name: &str) -> Option<ActivityIndicator> {
        match name {
            "actGravando" => Some(self.actGravando),
            "actDigitando" => Some(self.actDigitando),
            "actBaixandoAudioOutro" => Some(self.actBaixandoAudioOutro),
            "actTranscrevendoOutro" => Some(self.actTranscrevendoOutro),
            "actBaixandoAudioPropria" => Some(self.actBaixandoAudioPropria),
            "actTranscrevendoPropria" => Some(self.actTranscrevendoPropria),
            "actAnteriores" => Some(self.actAnteriores),
            "actChipGravando" => Some(self.actChipGravando),
            "actChipDigitando" => Some(self.actChipDigitando),
            _ => None,
        }
    }

    /// O ActivityIndicator que disparou o evento (`None` se o `sender` não é um ActivityIndicator deste form).
    pub fn sender_as_activity_indicator(&self, ui: &Ui, sender: ComponentId) -> Option<ActivityIndicator> {
        self.find_activity_indicator(ui.name(sender)?)
    }

    /// O Badge deste form com o nome (`None` se não há um Badge com ele).
    pub fn find_badge(&self, name: &str) -> Option<Badge> {
        match name {
            "bdgBot" => Some(self.bdgBot),
            _ => None,
        }
    }

    /// O Badge que disparou o evento (`None` se o `sender` não é um Badge deste form).
    pub fn sender_as_badge(&self, ui: &Ui, sender: ComponentId) -> Option<Badge> {
        self.find_badge(ui.name(sender)?)
    }

    /// O Banner deste form com o nome (`None` se não há um Banner com ele).
    pub fn find_banner(&self, name: &str) -> Option<Banner> {
        match name {
            "bnrAvisoChat" => Some(self.bnrAvisoChat),
            "bnrErroCampo" => Some(self.bnrErroCampo),
            _ => None,
        }
    }

    /// O Banner que disparou o evento (`None` se o `sender` não é um Banner deste form).
    pub fn sender_as_banner(&self, ui: &Ui, sender: ComponentId) -> Option<Banner> {
        self.find_banner(ui.name(sender)?)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnPesquisar" => Some(self.btnPesquisar),
            "btnPastas" => Some(self.btnPastas),
            "btnParticipantes" => Some(self.btnParticipantes),
            "btnChamadaVideo" => Some(self.btnChamadaVideo),
            "btnChamadaVoz" => Some(self.btnChamadaVoz),
            "btnTocarOutro" => Some(self.btnTocarOutro),
            "btnTranscreverOutro" => Some(self.btnTranscreverOutro),
            "btnVerTodasPostagem" => Some(self.btnVerTodasPostagem),
            "btnReenviarResposta" => Some(self.btnReenviarResposta),
            "btnApagarResposta" => Some(self.btnApagarResposta),
            "btnResponderPostagem" => Some(self.btnResponderPostagem),
            "btnTocarPropria" => Some(self.btnTocarPropria),
            "btnTranscreverPropria" => Some(self.btnTranscreverPropria),
            "btnApagarPropria" => Some(self.btnApagarPropria),
            "btnReenviarPropria" => Some(self.btnReenviarPropria),
            "btnAnteriores" => Some(self.btnAnteriores),
            "btnNovasMensagens" => Some(self.btnNovasMensagens),
            "btnIrAoFinal" => Some(self.btnIrAoFinal),
            "btnNaoResponderPostagem" => Some(self.btnNaoResponderPostagem),
            "btnRemoverAnexo" => Some(self.btnRemoverAnexo),
            "btnAnexar" => Some(self.btnAnexar),
            "btnEnviar" => Some(self.btnEnviar),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O FloatAnimation deste form com o nome (`None` se não há um FloatAnimation com ele).
    pub fn find_float_animation(&self, name: &str) -> Option<FloatAnimation> {
        match name {
            "anmPulsoAtividade" => Some(self.anmPulsoAtividade),
            _ => None,
        }
    }

    /// O FloatAnimation que disparou o evento (`None` se o `sender` não é um FloatAnimation deste form).
    pub fn sender_as_float_animation(&self, ui: &Ui, sender: ComponentId) -> Option<FloatAnimation> {
        self.find_float_animation(ui.name(sender)?)
    }

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "lytPastasOutro" => Some(self.lytPastasOutro),
            "lytPastasPropria" => Some(self.lytPastasPropria),
            _ => None,
        }
    }

    /// O FlowLayout que disparou o evento (`None` se o `sender` não é um FlowLayout deste form).
    pub fn sender_as_flow_layout(&self, ui: &Ui, sender: ComponentId) -> Option<FlowLayout> {
        self.find_flow_layout(ui.name(sender)?)
    }

    /// O Icon deste form com o nome (`None` se não há um Icon com ele).
    pub fn find_icon(&self, name: &str) -> Option<Icon> {
        match name {
            "icoOcultaOutro" => Some(self.icoOcultaOutro),
            "icoChamadaOutro" => Some(self.icoChamadaOutro),
            "icoPostagem" => Some(self.icoPostagem),
            "icoEnviandoResposta" => Some(self.icoEnviandoResposta),
            "icoOcultaPropria" => Some(self.icoOcultaPropria),
            "icoChamadaPropria" => Some(self.icoChamadaPropria),
            "icoEnviando" => Some(self.icoEnviando),
            "icoEnviada" => Some(self.icoEnviada),
            "icoEntregue" => Some(self.icoEntregue),
            "icoLida" => Some(self.icoLida),
            "icoFalhou" => Some(self.icoFalhou),
            "icoAnexoDoCampo" => Some(self.icoAnexoDoCampo),
            _ => None,
        }
    }

    /// O Icon que disparou o evento (`None` se o `sender` não é um Icon deste form).
    pub fn sender_as_icon(&self, ui: &Ui, sender: ComponentId) -> Option<Icon> {
        self.find_icon(ui.name(sender)?)
    }

    /// O Image deste form com o nome (`None` se não há um Image com ele).
    pub fn find_image(&self, name: &str) -> Option<Image> {
        match name {
            "imgMiniaturaAnexo" => Some(self.imgMiniaturaAnexo),
            _ => None,
        }
    }

    /// O Image que disparou o evento (`None` se o `sender` não é um Image deste form).
    pub fn sender_as_image(&self, ui: &Ui, sender: ComponentId) -> Option<Image> {
        self.find_image(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblTitulo" => Some(self.lblTitulo),
            "lblGravando" => Some(self.lblGravando),
            "lblDigitando" => Some(self.lblDigitando),
            "lblNestaConversa" => Some(self.lblNestaConversa),
            "lblSubtitulo" => Some(self.lblSubtitulo),
            "lblDia" => Some(self.lblDia),
            "lblUltimas" => Some(self.lblUltimas),
            "lblRemetente" => Some(self.lblRemetente),
            "lblNomeAudioOutro" => Some(self.lblNomeAudioOutro),
            "lblHoraAudioOutro" => Some(self.lblHoraAudioOutro),
            "lblTempoAudioOutro" => Some(self.lblTempoAudioOutro),
            "lblTranscricaoOutro" => Some(self.lblTranscricaoOutro),
            "lblTranscrevendoOutro" => Some(self.lblTranscrevendoOutro),
            "lblErroTranscricaoOutro" => Some(self.lblErroTranscricaoOutro),
            "lblHoraOutro" => Some(self.lblHoraOutro),
            "lblEmojiOutro" => Some(self.lblEmojiOutro),
            "lblHoraEmojiOutro" => Some(self.lblHoraEmojiOutro),
            "lblReveladaOutro" => Some(self.lblReveladaOutro),
            "lblOcultaOutro" => Some(self.lblOcultaOutro),
            "lblHoraOcultaOutro" => Some(self.lblHoraOcultaOutro),
            "lblDetalheChamadaOutro" => Some(self.lblDetalheChamadaOutro),
            "lblTituloChamadaOutro" => Some(self.lblTituloChamadaOutro),
            "lblParticipantesChamadaOutro" => Some(self.lblParticipantesChamadaOutro),
            "lblHoraChamadaOutro" => Some(self.lblHoraChamadaOutro),
            "lblPostagem" => Some(self.lblPostagem),
            "lblAutorPostagem" => Some(self.lblAutorPostagem),
            "lblTituloPostagem" => Some(self.lblTituloPostagem),
            "lblHoraPostagem" => Some(self.lblHoraPostagem),
            "lblContagemPostagem" => Some(self.lblContagemPostagem),
            "lblNovasPostagem" => Some(self.lblNovasPostagem),
            "lblNomeResposta" => Some(self.lblNomeResposta),
            "lblHoraResposta" => Some(self.lblHoraResposta),
            "lblApagadaResposta" => Some(self.lblApagadaResposta),
            "lblNaoEnviadaResposta" => Some(self.lblNaoEnviadaResposta),
            "lblNomeAudioPropria" => Some(self.lblNomeAudioPropria),
            "lblHoraAudioPropria" => Some(self.lblHoraAudioPropria),
            "lblTempoAudioPropria" => Some(self.lblTempoAudioPropria),
            "lblTranscricaoPropria" => Some(self.lblTranscricaoPropria),
            "lblTranscrevendoPropria" => Some(self.lblTranscrevendoPropria),
            "lblErroTranscricaoPropria" => Some(self.lblErroTranscricaoPropria),
            "lblHoraPropria" => Some(self.lblHoraPropria),
            "lblEmojiPropria" => Some(self.lblEmojiPropria),
            "lblHoraEmojiPropria" => Some(self.lblHoraEmojiPropria),
            "lblReveladaPropria" => Some(self.lblReveladaPropria),
            "lblOcultaPropria" => Some(self.lblOcultaPropria),
            "lblHoraOcultaPropria" => Some(self.lblHoraOcultaPropria),
            "lblDetalheChamadaPropria" => Some(self.lblDetalheChamadaPropria),
            "lblTituloChamadaPropria" => Some(self.lblTituloChamadaPropria),
            "lblParticipantesChamadaPropria" => Some(self.lblParticipantesChamadaPropria),
            "lblHoraChamadaPropria" => Some(self.lblHoraChamadaPropria),
            "lblNaoEnviada" => Some(self.lblNaoEnviada),
            "lblEnvioPropria" => Some(self.lblEnvioPropria),
            "lblAnteriores" => Some(self.lblAnteriores),
            "lblChipAtividade" => Some(self.lblChipAtividade),
            "lblRespondendoPostagem" => Some(self.lblRespondendoPostagem),
            "lblResumoRespondendo" => Some(self.lblResumoRespondendo),
            "lblNomeAnexo" => Some(self.lblNomeAnexo),
            "lblTamanhoAnexo" => Some(self.lblTamanhoAnexo),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O Layout deste form com o nome (`None` se não há um Layout com ele).
    pub fn find_layout(&self, name: &str) -> Option<Layout> {
        match name {
            "lytAvatarChat" => Some(self.lytAvatarChat),
            "lytTextos" => Some(self.lytTextos),
            "lytLinhaTitulo" => Some(self.lytLinhaTitulo),
            "lytSubtitulo" => Some(self.lytSubtitulo),
            "lytMensagens" => Some(self.lytMensagens),
            "lytDia" => Some(self.lytDia),
            "lytUltimas" => Some(self.lytUltimas),
            "lytVaoRemetente" => Some(self.lytVaoRemetente),
            "lytAudiosOutro" => Some(self.lytAudiosOutro),
            "lytAudioOutro" => Some(self.lytAudioOutro),
            "lytTocadorOutro" => Some(self.lytTocadorOutro),
            "lytTempoAudioOutro" => Some(self.lytTempoAudioOutro),
            "lytTranscricaoOutro" => Some(self.lytTranscricaoOutro),
            "lytTranscrevendoOutro" => Some(self.lytTranscrevendoOutro),
            "lytOcultaOutro" => Some(self.lytOcultaOutro),
            "lytCabecalhoChamadaOutro" => Some(self.lytCabecalhoChamadaOutro),
            "lytTextosChamadaOutro" => Some(self.lytTextosChamadaOutro),
            "lytCabecalhoPostagem" => Some(self.lytCabecalhoPostagem),
            "lytLinhaPostagem" => Some(self.lytLinhaPostagem),
            "lytConteudoPostagem" => Some(self.lytConteudoPostagem),
            "lytContagemPostagem" => Some(self.lytContagemPostagem),
            "lytRespostasPostagem" => Some(self.lytRespostasPostagem),
            "lytRespostaPostagem" => Some(self.lytRespostaPostagem),
            "lytCabecaResposta" => Some(self.lytCabecaResposta),
            "lytFalhaResposta" => Some(self.lytFalhaResposta),
            "lytAvatarResposta" => Some(self.lytAvatarResposta),
            "lytLinhaPropria" => Some(self.lytLinhaPropria),
            "lytAudiosPropria" => Some(self.lytAudiosPropria),
            "lytAudioPropria" => Some(self.lytAudioPropria),
            "lytTocadorPropria" => Some(self.lytTocadorPropria),
            "lytTempoAudioPropria" => Some(self.lytTempoAudioPropria),
            "lytTranscricaoPropria" => Some(self.lytTranscricaoPropria),
            "lytTranscrevendoPropria" => Some(self.lytTranscrevendoPropria),
            "lytOcultaPropria" => Some(self.lytOcultaPropria),
            "lytCabecalhoChamadaPropria" => Some(self.lytCabecalhoChamadaPropria),
            "lytTextosChamadaPropria" => Some(self.lytTextosChamadaPropria),
            "lytStatusPropria" => Some(self.lytStatusPropria),
            "lytFalhaPropria" => Some(self.lytFalhaPropria),
            "lytEnvioPropria" => Some(self.lytEnvioPropria),
            "lytAnteriores" => Some(self.lytAnteriores),
            "lytNovasMensagens" => Some(self.lytNovasMensagens),
            "lytIrAoFinal" => Some(self.lytIrAoFinal),
            "lytAtividadeAcima" => Some(self.lytAtividadeAcima),
            "lytTextosRespondendo" => Some(self.lytTextosRespondendo),
            "lytAnexosDoCampo" => Some(self.lytAnexosDoCampo),
            "lytAnexoDoCampo" => Some(self.lytAnexoDoCampo),
            "lytMiniaturaAnexo" => Some(self.lytMiniaturaAnexo),
            "lytTextosAnexo" => Some(self.lytTextosAnexo),
            "lytBarraCampo" => Some(self.lytBarraCampo),
            "lytEnviar" => Some(self.lytEnviar),
            "lytColunaAnexar" => Some(self.lytColunaAnexar),
            "lytColunaEnviar" => Some(self.lytColunaEnviar),
            "lytLinhaAtividade" => Some(self.lytLinhaAtividade),
            "lytLinhaGravando" => Some(self.lytLinhaGravando),
            "lytLinhaDigitando" => Some(self.lytLinhaDigitando),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O Markdown deste form com o nome (`None` se não há um Markdown com ele).
    pub fn find_markdown(&self, name: &str) -> Option<Markdown> {
        match name {
            "mdTextoOutro" => Some(self.mdTextoOutro),
            "mdReveladaOutro" => Some(self.mdReveladaOutro),
            "mdTextoPostagem" => Some(self.mdTextoPostagem),
            "mdTextoResposta" => Some(self.mdTextoResposta),
            "mdTextoPropria" => Some(self.mdTextoPropria),
            "mdReveladaPropria" => Some(self.mdReveladaPropria),
            _ => None,
        }
    }

    /// O Markdown que disparou o evento (`None` se o `sender` não é um Markdown deste form).
    pub fn sender_as_markdown(&self, ui: &Ui, sender: ComponentId) -> Option<Markdown> {
        self.find_markdown(ui.name(sender)?)
    }

    /// O Memo deste form com o nome (`None` se não há um Memo com ele).
    pub fn find_memo(&self, name: &str) -> Option<Memo> {
        match name {
            "memMensagem" => Some(self.memMensagem),
            _ => None,
        }
    }

    /// O Memo que disparou o evento (`None` se o `sender` não é um Memo deste form).
    pub fn sender_as_memo(&self, ui: &Ui, sender: ComponentId) -> Option<Memo> {
        self.find_memo(ui.name(sender)?)
    }

    /// O OpenDialog deste form com o nome (`None` se não há um OpenDialog com ele).
    pub fn find_open_dialog(&self, name: &str) -> Option<OpenDialog> {
        match name {
            "dlgAnexos" => Some(self.dlgAnexos),
            _ => None,
        }
    }

    /// O OpenDialog que disparou o evento (`None` se o `sender` não é um OpenDialog deste form).
    pub fn sender_as_open_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<OpenDialog> {
        self.find_open_dialog(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlCabecalho" => Some(self.pnlCabecalho),
            "pnlAvatar" => Some(self.pnlAvatar),
            "pnlDivisorCabecalho" => Some(self.pnlDivisorCabecalho),
            "pnlMensagem" => Some(self.pnlMensagem),
            "pnlDia" => Some(self.pnlDia),
            "pnlTracoUltimas" => Some(self.pnlTracoUltimas),
            "pnlRotuloUltimas" => Some(self.pnlRotuloUltimas),
            "pnlBolhaOutro" => Some(self.pnlBolhaOutro),
            "pnlEmojiOutro" => Some(self.pnlEmojiOutro),
            "pnlHoraEmojiOutro" => Some(self.pnlHoraEmojiOutro),
            "pnlOcultaOutro" => Some(self.pnlOcultaOutro),
            "pnlChamadaOutro" => Some(self.pnlChamadaOutro),
            "pnlIconeChamadaOutro" => Some(self.pnlIconeChamadaOutro),
            "pnlMarcaOutro1" => Some(self.pnlMarcaOutro1),
            "pnlMarcaOutro2" => Some(self.pnlMarcaOutro2),
            "pnlMarcaOutro3" => Some(self.pnlMarcaOutro3),
            "pnlPostagem" => Some(self.pnlPostagem),
            "pnlDivisorPostagem" => Some(self.pnlDivisorPostagem),
            "pnlDivisorRespostas" => Some(self.pnlDivisorRespostas),
            "pnlRespostasPostagem" => Some(self.pnlRespostasPostagem),
            "pnlNovasPostagem" => Some(self.pnlNovasPostagem),
            "pnlBolhaPropria" => Some(self.pnlBolhaPropria),
            "pnlEmojiPropria" => Some(self.pnlEmojiPropria),
            "pnlHoraEmojiPropria" => Some(self.pnlHoraEmojiPropria),
            "pnlOcultaPropria" => Some(self.pnlOcultaPropria),
            "pnlChamadaPropria" => Some(self.pnlChamadaPropria),
            "pnlIconeChamadaPropria" => Some(self.pnlIconeChamadaPropria),
            "pnlMarcaPropria1" => Some(self.pnlMarcaPropria1),
            "pnlMarcaPropria2" => Some(self.pnlMarcaPropria2),
            "pnlMarcaPropria3" => Some(self.pnlMarcaPropria3),
            "pnlEstadoMensagens" => Some(self.pnlEstadoMensagens),
            "pnlAnteriores" => Some(self.pnlAnteriores),
            "pnlCampo" => Some(self.pnlCampo),
            "pnlChipAtividade" => Some(self.pnlChipAtividade),
            "pnlRespondendoPostagem" => Some(self.pnlRespondendoPostagem),
            "pnlAnexoDoCampo" => Some(self.pnlAnexoDoCampo),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O ProgressBar deste form com o nome (`None` se não há um ProgressBar com ele).
    pub fn find_progress_bar(&self, name: &str) -> Option<ProgressBar> {
        match name {
            "prgEnvioPropria" => Some(self.prgEnvioPropria),
            _ => None,
        }
    }

    /// O ProgressBar que disparou o evento (`None` se o `sender` não é um ProgressBar deste form).
    pub fn sender_as_progress_bar(&self, ui: &Ui, sender: ComponentId) -> Option<ProgressBar> {
        self.find_progress_bar(ui.name(sender)?)
    }

    /// O Rectangle deste form com o nome (`None` se não há um Rectangle com ele).
    pub fn find_rectangle(&self, name: &str) -> Option<Rectangle> {
        match name {
            "rctBarraRespondendo" => Some(self.rctBarraRespondendo),
            "rctGravandoInicio" => Some(self.rctGravandoInicio),
            "rctGravandoFim" => Some(self.rctGravandoFim),
            "rctGravandoMeio" => Some(self.rctGravandoMeio),
            "rctDigitandoInicio" => Some(self.rctDigitandoInicio),
            "rctDigitandoFim" => Some(self.rctDigitandoFim),
            "rctDigitandoMeio" => Some(self.rctDigitandoMeio),
            _ => None,
        }
    }

    /// O Rectangle que disparou o evento (`None` se o `sender` não é um Rectangle deste form).
    pub fn sender_as_rectangle(&self, ui: &Ui, sender: ComponentId) -> Option<Rectangle> {
        self.find_rectangle(ui.name(sender)?)
    }

    /// O Timer deste form com o nome (`None` se não há um Timer com ele).
    pub fn find_timer(&self, name: &str) -> Option<Timer> {
        match name {
            "tmrAudio" => Some(self.tmrAudio),
            _ => None,
        }
    }

    /// O Timer que disparou o evento (`None` se o `sender` não é um Timer deste form).
    pub fn sender_as_timer(&self, ui: &Ui, sender: ComponentId) -> Option<Timer> {
        self.find_timer(ui.name(sender)?)
    }

    /// O VirtualList deste form com o nome (`None` se não há um VirtualList com ele).
    pub fn find_virtual_list(&self, name: &str) -> Option<VirtualList> {
        match name {
            "lstMensagens" => Some(self.lstMensagens),
            "lstAnexosDoCampo" => Some(self.lstAnexosDoCampo),
            _ => None,
        }
    }

    /// O VirtualList que disparou o evento (`None` se o `sender` não é um VirtualList deste form).
    pub fn sender_as_virtual_list(&self, ui: &Ui, sender: ComponentId) -> Option<VirtualList> {
        self.find_virtual_list(ui.name(sender)?)
    }

    /// O Waveform deste form com o nome (`None` se não há um Waveform com ele).
    pub fn find_waveform(&self, name: &str) -> Option<Waveform> {
        match name {
            "wavAudioOutro" => Some(self.wavAudioOutro),
            "wavAudioPropria" => Some(self.wavAudioPropria),
            _ => None,
        }
    }

    /// O Waveform que disparou o evento (`None` se o `sender` não é um Waveform deste form).
    pub fn sender_as_waveform(&self, ui: &Ui, sender: ComponentId) -> Option<Waveform> {
        self.find_waveform(ui.name(sender)?)
    }
}
