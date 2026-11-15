//! As rotas de anexo do servidor e o armazenamento (o MinIO), falsos (TODO 4.2): respondem como o
//! `src/anexos.ts` do servidor (doc 01 §8.2) pelo despachante do [`ServidorHttpFalso`]:
//! - `PUT /api/anexo`: o novo ganha o id, o `upload_status` 0 e a URL de envio
//!   (`/storage/conversa/<identificador>?X-Amz-Signature=<n>`); o que já existe volta com
//!   `existe: true`, o id em texto e a URL de leitura, de qualquer estado (pegadinha 38). Com o
//!   [`AnexosFalsos::renovar_a_url`], o que não está pronto ganha outra URL de envio (o pedido S51);
//! - `GET /api/anexo/existe`: o `upload_status` de cada um;
//! - `PUT /storage/...`: guarda o tamanho e o [`ResumoFnv`] do corpo, se a assinatura for a última
//!   dada (senão, o 403 do MinIO). O [`AnexosFalsos::recusar_envios`] dá o 403 aos próximos (a URL
//!   vencida; o [`AnexosFalsos::recusar_envios_como_o_garage`], o 400 do Garage) e o
//!   [`AnexosFalsos::cortar_o_proximo_envio`] fecha a conexão sem guardar (a rede que caiu);
//! - `POST /api/anexo/confirmar`: 404 sem o anexo, 400 sem o objeto, e o pronto (1).
//!
//! Uso: `servidor.despachar(move |r| anexos.responder(r).or_else(|| sincronizacao_vazia(r)))`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use crate::servidor_http::{RequisicaoRecebida, RespostaFalsa, ServidorHttpFalso};

/// O objeto que chegou ao armazenamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjetoGuardado {
    pub tamanho: u64,
    pub resumo: u64,
}

/// Um anexo do servidor falso.
#[derive(Debug, Clone)]
struct AnexoFalso {
    id: i64,
    tipo: i64,
    tamanho: i64,
    /// 0 pendente, 1 concluído, 2 falhou.
    status: i32,
    /// A assinatura da última URL de envio dada.
    assinatura: u32,
    objeto: Option<ObjetoGuardado>,
    /// O corpo do último `PUT /anexo` dele.
    pedido: Value,
}

#[derive(Default)]
struct EstadoDosAnexos {
    anexos: HashMap<String, AnexoFalso>,
    proximo_id: i64,
    proxima_assinatura: u32,
    renovar: bool,
    recusar: usize,
    cortar: bool,
    envios: usize,
    /// O `recusar` com o 400 do Garage, e não o 403 do MinIO.
    recusar_como_o_garage: bool,
}

/// O servidor de anexos falso (clonar é barato: o mesmo estado).
#[derive(Clone)]
pub struct AnexosFalsos {
    base: String,
    estado: Arc<Mutex<EstadoDosAnexos>>,
}

impl AnexosFalsos {
    /// As rotas no `servidor` (só o endereço dele: o despachante é de quem chama).
    pub fn novo(servidor: &ServidorHttpFalso) -> Self {
        Self {
            base: servidor.url(""),
            estado: Arc::new(Mutex::new(EstadoDosAnexos {
                proximo_id: 500,
                ..EstadoDosAnexos::default()
            })),
        }
    }

    fn estado(&self) -> MutexGuard<'_, EstadoDosAnexos> {
        self.estado.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// O servidor como o S51 pede: o anexo que não está pronto ganha outra URL de envio no `PUT
    /// /anexo` (o de hoje devolve a de leitura).
    pub fn renovar_a_url(&self, renovar: bool) {
        self.estado().renovar = renovar;
    }

    /// Os próximos `quantos` envios ao armazenamento levam o 403 (a URL vencida), sem guardar.
    pub fn recusar_envios(&self, quantos: usize) {
        let mut estado = self.estado();
        estado.recusar = quantos;
        estado.recusar_como_o_garage = false;
    }

    /// Os próximos `quantos` envios ao armazenamento levam o 400 do Garage (a URL vencida: o
    /// `InvalidRequest` "Date is too old"), sem guardar.
    pub fn recusar_envios_como_o_garage(&self, quantos: usize) {
        let mut estado = self.estado();
        estado.recusar = quantos;
        estado.recusar_como_o_garage = true;
    }

    /// O próximo envio ao armazenamento é lido e a conexão fecha sem resposta, sem guardar.
    pub fn cortar_o_proximo_envio(&self) {
        self.estado().cortar = true;
    }

    /// Cadastra o anexo (ou troca o que já estava) no `status` (0, 1 ou 2), com o `objeto` no
    /// armazenamento ou sem ele: o pendente que caiu, o que subiu sem confirmar (o web, W3), o que
    /// a tarefa do servidor marcou como falhou. Fica sem URL de envio que valha.
    pub fn cadastrar(&self, identificador: &str, status: i32, objeto: Option<ObjetoGuardado>) {
        let mut estado = self.estado();
        estado.proximo_id += 1;
        let id = estado.proximo_id;
        let id = estado.anexos.get(identificador).map_or(id, |a| a.id);
        estado.anexos.insert(
            identificador.to_owned(),
            AnexoFalso {
                id,
                tipo: 3,
                tamanho: objeto.map_or(0, |o| o.tamanho as i64),
                status,
                assinatura: 0,
                objeto,
                pedido: Value::Null,
            },
        );
    }

    /// O objeto guardado do identificador.
    pub fn objeto(&self, identificador: &str) -> Option<ObjetoGuardado> {
        self.estado().anexos.get(identificador).and_then(|a| a.objeto)
    }

    /// O `upload_status` do identificador.
    pub fn status(&self, identificador: &str) -> Option<i32> {
        self.estado().anexos.get(identificador).map(|a| a.status)
    }

    /// O id que o servidor deu ao identificador (o do `avatar_anexo_id`, o dos conteúdos).
    pub fn id(&self, identificador: &str) -> Option<i64> {
        self.estado().anexos.get(identificador).map(|a| a.id)
    }

    /// O identificador do anexo `id` (o `avatar_url` do grupo, como o servidor monta: o nome do
    /// objeto termina no identificador).
    pub fn identificador_do_id(&self, id: i64) -> Option<String> {
        self.estado()
            .anexos
            .iter()
            .find(|(_, a)| a.id == id)
            .map(|(identificador, _)| identificador.clone())
    }

    /// O corpo do último `PUT /anexo` do identificador.
    pub fn pedido(&self, identificador: &str) -> Option<Value> {
        self.estado().anexos.get(identificador).map(|a| a.pedido.clone())
    }

    /// Os identificadores cadastrados.
    pub fn identificadores(&self) -> Vec<String> {
        let mut todos: Vec<String> = self.estado().anexos.keys().cloned().collect();
        todos.sort();
        todos
    }

    /// Quantos envios chegaram ao armazenamento (os recusados e os cortados também).
    pub fn envios(&self) -> usize {
        self.estado().envios
    }

    /// A resposta às rotas de anexo e do armazenamento; `None` para as outras.
    pub fn responder(&self, r: &RequisicaoRecebida) -> Option<RespostaFalsa> {
        match (r.metodo.as_str(), r.caminho()) {
            ("PUT", "/api/anexo") => Some(self.incluir(r)),
            ("GET", "/api/anexo/existe") => Some(self.existe(r)),
            ("POST", "/api/anexo/confirmar") => Some(self.confirmar(r)),
            ("PUT", caminho) if caminho.starts_with("/storage/conversa/") => Some(self.guardar(r, caminho)),
            _ => None,
        }
    }

    fn url_de_envio(&self, identificador: &str, assinatura: u32) -> String {
        format!(
            "{}/storage/conversa/{identificador}?X-Amz-Expires=300&X-Amz-Signature={assinatura}",
            self.base
        )
    }

    fn incluir(&self, r: &RequisicaoRecebida) -> RespostaFalsa {
        let pedido: Value = serde_json::from_str(r.corpo_texto().unwrap_or_default()).expect("o PUT /anexo é JSON");
        let identificador = pedido["identificador"].as_str().expect("o identificador").to_owned();
        let tamanho = pedido["tamanho"].as_i64().expect("o tamanho");
        if tamanho > 1024 * 1024 * 1024 {
            return RespostaFalsa::json(400, r#"{"error":"Arquivo muito grande!"}"#);
        }
        let mut estado = self.estado();
        estado.proxima_assinatura += 1;
        let assinatura = estado.proxima_assinatura;
        let renovar = estado.renovar;
        if let Some(anexo) = estado.anexos.get_mut(&identificador) {
            anexo.pedido = pedido;
            if renovar && anexo.status != 1 {
                anexo.assinatura = assinatura;
                anexo.status = 0;
                let id = anexo.id;
                drop(estado);
                return RespostaFalsa::json(
                    200,
                    &json!({"existe": false, "id": id, "upload_url": self.url_de_envio(&identificador, assinatura), "upload_status": 0})
                        .to_string(),
                );
            }
            let id = anexo.id;
            drop(estado);
            let leitura = format!(
                "{}/storage/conversa/{identificador}?X-Amz-Expires=600&X-Amz-Signature=leitura",
                self.base
            );
            return RespostaFalsa::json(
                200,
                &json!({"existe": true, "id": id.to_string(), "upload_url": leitura}).to_string(),
            );
        }
        estado.proximo_id += 1;
        let id = estado.proximo_id;
        estado.anexos.insert(
            identificador.clone(),
            AnexoFalso {
                id,
                tipo: pedido["tipo"].as_i64().unwrap_or_default(),
                tamanho,
                status: 0,
                assinatura,
                objeto: None,
                pedido,
            },
        );
        drop(estado);
        RespostaFalsa::json(
            200,
            &json!({"existe": false, "id": id, "upload_url": self.url_de_envio(&identificador, assinatura), "upload_status": 0})
                .to_string(),
        )
    }

    fn existe(&self, r: &RequisicaoRecebida) -> RespostaFalsa {
        let identificador = r.parametro("identificador").unwrap_or_default();
        let estado = self.estado();
        let corpo = match estado.anexos.get(&identificador) {
            Some(anexo) => json!({
                "existe": true, "id": anexo.id, "identificador": identificador, "tipo": anexo.tipo,
                "tamanho": anexo.tamanho, "upload_status": anexo.status,
            }),
            None => json!({"existe": false}),
        };
        RespostaFalsa::json(200, &corpo.to_string())
    }

    fn confirmar(&self, r: &RequisicaoRecebida) -> RespostaFalsa {
        let identificador = r.parametro("identificador").unwrap_or_default();
        let mut estado = self.estado();
        let Some(anexo) = estado.anexos.get_mut(&identificador) else {
            return RespostaFalsa::json(404, r#"{"error":"Anexo não encontrado"}"#);
        };
        if anexo.status != 1 {
            if anexo.objeto.is_none() {
                return RespostaFalsa::json(400, r#"{"error":"Arquivo não encontrado no armazenamento"}"#);
            }
            anexo.status = 1;
        }
        RespostaFalsa::json(200, r#"{"confirmado":true,"upload_status":1}"#)
    }

    fn guardar(&self, r: &RequisicaoRecebida, caminho: &str) -> RespostaFalsa {
        let identificador = caminho.trim_start_matches("/storage/conversa/").to_owned();
        let assinatura: Option<u32> = r.parametro("X-Amz-Signature").and_then(|a| a.parse().ok());
        let mut estado = self.estado();
        estado.envios += 1;
        if estado.cortar {
            estado.cortar = false;
            return RespostaFalsa::fechar_sem_responder();
        }
        let negado = || {
            RespostaFalsa::com_corpo(
                403,
                "application/xml",
                b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><Error><Code>AccessDenied</Code><Message>Request has expired</Message></Error>"
                    .to_vec(),
            )
        };
        if estado.recusar > 0 {
            estado.recusar -= 1;
            if estado.recusar_como_o_garage {
                return RespostaFalsa::com_corpo(
                    400,
                    "application/xml",
                    b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><Error><Code>InvalidRequest</Code><Message>Bad request: Date is too old</Message><Region>garage</Region></Error>"
                        .to_vec(),
                );
            }
            return negado();
        }
        let Some(anexo) = estado.anexos.get_mut(&identificador) else {
            return negado();
        };
        if assinatura != Some(anexo.assinatura) {
            return negado();
        }
        anexo.objeto = Some(ObjetoGuardado {
            tamanho: r.tamanho_do_corpo,
            resumo: r.resumo_do_corpo,
        });
        RespostaFalsa::vazia(200)
    }
}
