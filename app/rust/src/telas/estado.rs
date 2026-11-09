/// O estado de uma tela que carrega dados (≈ `UiState` do Kotlin). Um lugar só decide o que
/// aparece: a lista, o vazio, o erro e o "carregando" não brigam entre si.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum EstadoDaTela<T> {
    #[default]
    Carregando,
    /// Os dados. Com `atualizando`, uma carga nova está a caminho sem tirar da tela o que já está.
    Conteudo {
        dados: T,
        atualizando: bool,
    },
    Vazio,
    /// O texto para a pessoa (o erro técnico vai para o registro, não para a tela).
    Erro(String),
}

impl<T> EstadoDaTela<T> {
    /// Uma carga nova começou: o conteúdo fica, marcado como "atualizando"; o resto vira
    /// "carregando".
    pub fn recarregando(self) -> Self {
        match self {
            EstadoDaTela::Conteudo { dados, .. } => EstadoDaTela::Conteudo {
                dados,
                atualizando: true,
            },
            _ => EstadoDaTela::Carregando,
        }
    }
}

impl<T> EstadoDaTela<Vec<T>> {
    /// A lista como conteúdo, ou o vazio (≈ `comoUiState` do Kotlin).
    pub fn da_lista(lista: Vec<T>) -> Self {
        if lista.is_empty() {
            EstadoDaTela::Vazio
        } else {
            EstadoDaTela::Conteudo {
                dados: lista,
                atualizando: false,
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn lista_vazia_e_o_vazio() {
        assert_eq!(EstadoDaTela::<Vec<u8>>::da_lista(vec![]), EstadoDaTela::Vazio);
        assert_eq!(
            EstadoDaTela::da_lista(vec![1]),
            EstadoDaTela::Conteudo {
                dados: vec![1],
                atualizando: false
            }
        );
    }

    #[test]
    fn recarregar_mantem_o_conteudo_na_tela() {
        let com_dados = EstadoDaTela::da_lista(vec!["a"]);
        assert_eq!(
            com_dados.recarregando(),
            EstadoDaTela::Conteudo {
                dados: vec!["a"],
                atualizando: true
            }
        );
        assert_eq!(
            EstadoDaTela::<Vec<u8>>::Erro("x".into()).recarregando(),
            EstadoDaTela::Carregando
        );
        assert_eq!(EstadoDaTela::<Vec<u8>>::Vazio.recarregando(), EstadoDaTela::Carregando);
    }
}
