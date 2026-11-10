//! O teste manual da DPAPI em outra conta do Windows (TODO 1.12): a sessão gravada numa conta não
//! se abre em outra.
//!
//! 1. Na conta A: `cargo run -p conversa-sessao --example conferir-sessao -- gravar C:\Users\Public\sessao-teste.dat`
//! 2. Ainda na A: `target\debug\examples\conferir-sessao.exe ler C:\Users\Public\sessao-teste.dat`
//!    deve dizer "decifrou".
//! 3. Na conta B (outra conta do Windows, no mesmo computador): copiar o `conferir-sessao.exe` e rodar
//!    `conferir-sessao.exe ler C:\Users\Public\sessao-teste.dat`, que deve dizer "não decifrou".
//! 4. Apagar o `sessao-teste.dat`.
//!
//! A sessão gravada é de mentira (o token é `token-de-teste`), e nada do conteúdo é impresso.

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    use conversa_modelo::Segredo;
    use conversa_modelo::sessao::Sessao;
    use conversa_sessao::{Dpapi, SessaoStore};

    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let (Some(acao), Some(arquivo)) = (argumentos.first(), argumentos.get(1)) else {
        eprintln!("uso: conferir-sessao gravar|ler <arquivo>");
        return std::process::ExitCode::from(2);
    };
    let store = SessaoStore::novo(arquivo.into(), Dpapi::da_sessao());
    match acao.as_str() {
        "gravar" => {
            let sessao = Sessao {
                token: Segredo::new("token-de-teste"),
                usuario_id: 1,
                nome: "Teste".into(),
                email: None,
                telefone: None,
                avatar_identificador: None,
                dispositivo_id: None,
            };
            match store.salvar(&sessao) {
                Ok(()) => println!("gravou {arquivo} com a DPAPI desta conta"),
                Err(e) => {
                    eprintln!("não gravou: {e}");
                    return std::process::ExitCode::FAILURE;
                }
            }
        }
        "ler" => match store.ler() {
            Ok(Some(_)) => println!("decifrou: esta é a conta que gravou"),
            Ok(None) => println!("não há sessão em {arquivo}"),
            Err(e) => println!("não decifrou: {e}"),
        },
        _ => {
            eprintln!("uso: conferir-sessao gravar|ler <arquivo>");
            return std::process::ExitCode::from(2);
        }
    }
    std::process::ExitCode::SUCCESS
}

#[cfg(not(windows))]
fn main() {
    eprintln!("a DPAPI é do Windows");
}
