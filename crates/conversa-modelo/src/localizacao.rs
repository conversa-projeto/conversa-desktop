//! A localização do conteúdo tipo 9 (≈ K `core/model` `Localizacao.kt`; doc 01 §10.16). As
//! fórmulas de distância e tempo entram com a localização (Etapa 10).

#[derive(Debug, Clone, PartialEq)]
pub struct PontoMapa {
    pub lat: f64,
    pub lng: f64,
    pub nome: Option<String>,
}

/// Um ponto é um local; dois são um trajeto (origem e destino). `rota` é a *polyline* do OSRM
/// (precisão 5); `distancia` em metros e `duracao` em segundos. O trajeto sem rota (o OSRM falhou)
/// leva só a distância em linha reta.
#[derive(Debug, Clone, PartialEq)]
pub struct Localizacao {
    pub pontos: Vec<PontoMapa>,
    pub rota: Option<String>,
    pub distancia: Option<f64>,
    pub duracao: Option<f64>,
}

impl Localizacao {
    pub fn trajeto(&self) -> bool {
        self.pontos.len() == 2
    }
}
