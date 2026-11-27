//! Os avisos de terceiros do Conversa (TODO 9.5, FC-907, DSK-32; doc 07 D19).
//!
//! Lê o grafo de dependências pelo `cargo deny list` (o mesmo que o `cargo deny check` confere, com
//! as plataformas do `deny.toml`), os dados de cada crate pelo `cargo metadata` (a expressão da
//! licença, o endereço e a pasta, de onde saem os arquivos de licença do pacote) e os componentes
//! que não são crates pelo `app/avisos/outros.json` (o binário da libwebrtc, as figurinhas, os
//! ícones, a fonte). Grava:
//!
//! - `app/avisos/terceiros.tsv`: a lista que o "Sobre" mostra (o nome, a versão, a licença, a
//!   origem e o tipo), embutida no app;
//! - `app/avisos/AVISOS-DE-TERCEIROS.txt`: a mesma lista com os textos das licenças (cada texto
//!   igual uma vez só), que vai ao lado do executável no instalador (`publish.windows.files`).
//!
//! Os crates do próprio workspace (o app e os `conversa-*`) ficam de fora: são do Conversa.
//! `--conferir` não grava: sai com 1 se os arquivos não forem os que seriam gerados.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde_json::Value;

const LISTA: &str = "app/avisos/terceiros.tsv";
const AVISOS: &str = "app/avisos/AVISOS-DE-TERCEIROS.txt";
const OUTROS: &str = "app/avisos/outros.json";

/// Um componente nos avisos: um crate do `Cargo.lock` ou um item do `outros.json`.
struct Componente {
    nome: String,
    versao: String,
    licenca: String,
    origem: String,
    tipo: String,
    endereco: String,
    nota: String,
    /// Os índices dos textos de licença ([`Textos`]).
    textos: Vec<usize>,
}

/// Os textos das licenças, cada um uma vez só, na ordem em que apareceram.
#[derive(Default)]
struct Textos {
    lista: Vec<(String, String)>,
    indice: HashMap<String, usize>,
}

impl Textos {
    /// O índice do `texto` (normalizado), com o `titulo` de quem o trouxe primeiro.
    fn guardar(&mut self, titulo: String, texto: &str) -> Option<usize> {
        let texto = normalizar(texto);
        if texto.is_empty() {
            return None;
        }
        if let Some(&i) = self.indice.get(&texto) {
            return Some(i);
        }
        let i = self.lista.len();
        self.indice.insert(texto.clone(), i);
        self.lista.push((titulo, texto));
        Some(i)
    }
}

fn normalizar(texto: &str) -> String {
    let texto = texto
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let linhas: Vec<&str> = texto.lines().map(str::trim_end).collect();
    linhas.join("\n").trim_matches('\n').to_string()
}

fn main() -> ExitCode {
    let conferir = std::env::args().any(|a| a == "--conferir");
    match gerar(conferir) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(erro) => {
            eprintln!("avisos-de-terceiros: {erro}");
            ExitCode::FAILURE
        }
    }
}

fn raiz() -> Result<PathBuf, String> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| format!("a raiz do workspace: {e}"))
}

/// Roda o `cargo` na raiz e devolve o JSON da saída.
fn cargo_json(raiz: &Path, argumentos: &[&str]) -> Result<Value, String> {
    let saida = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .args(argumentos)
        .current_dir(raiz)
        .output()
        .map_err(|e| format!("cargo {}: {e}", argumentos.join(" ")))?;
    if !saida.status.success() {
        return Err(format!(
            "cargo {} falhou: {}",
            argumentos.join(" "),
            String::from_utf8_lossy(&saida.stderr)
        ));
    }
    serde_json::from_slice(&saida.stdout).map_err(|e| format!("cargo {}: {e}", argumentos.join(" ")))
}

fn texto(valor: &Value, campo: &str) -> String {
    valor
        .get(campo)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// Um campo da lista em uma linha só (o TSV não tem aspas).
fn campo(texto: &str) -> String {
    texto.replace(['\t', '\n', '\r'], " ")
}

/// A origem do crate, sem caminho da máquina: `crates.io`, `Aylis` (pela worktree), `git`.
fn origem(fonte: &str) -> String {
    if fonte.starts_with("registry+") {
        "crates.io".into()
    } else if fonte.starts_with("git+") {
        "git".into()
    } else if fonte.contains("/.aylis/") || fonte.contains("/aylis") {
        "Aylis".into()
    } else {
        "caminho".into()
    }
}

/// Se o nome de arquivo é de licença (`LICENSE`, `LICENSE-MIT`, `COPYING`, `NOTICE`...).
fn e_de_licenca(nome: &str) -> bool {
    let nome = nome.to_ascii_lowercase();
    let comeco = ["license", "licence", "copying", "copyright", "notice", "unlicense"]
        .iter()
        .any(|c| nome.starts_with(c));
    let codigo = [".rs", ".toml", ".json", ".yml", ".yaml", ".html", ".py", ".sh"]
        .iter()
        .any(|e| nome.ends_with(e));
    comeco && !codigo
}

/// Os arquivos de licença da pasta (e de uma subpasta `LICENSES/`), em ordem.
fn arquivos_de_licenca(pasta: &Path) -> Vec<PathBuf> {
    let mut achados = Vec::new();
    let Ok(entradas) = std::fs::read_dir(pasta) else {
        return achados;
    };
    for caminho in entradas.flatten().map(|e| e.path()) {
        let nome = caminho
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if caminho.is_file() && e_de_licenca(&nome) {
            achados.push(caminho);
        } else if caminho.is_dir() && nome.eq_ignore_ascii_case("licenses") {
            achados.extend(
                std::fs::read_dir(&caminho)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.is_file()),
            );
        }
    }
    achados.sort();
    achados
}

/// Os textos de licença de um crate: os arquivos da pasta dele; sem nenhum, num crate por caminho
/// (os do Aylis), os da pasta de cima mais próxima que tiver (até a raiz do repositório dele).
fn textos_do_crate(pacote: &Value, nome: &str, textos: &mut Textos) -> Vec<usize> {
    let manifesto = PathBuf::from(texto(pacote, "manifest_path"));
    let Some(pasta) = manifesto.parent() else {
        return Vec::new();
    };
    let mut arquivos = arquivos_de_licenca(pasta);
    let arquivo_declarado = texto(pacote, "license_file");
    if !arquivo_declarado.is_empty() {
        let declarado = pasta.join(&arquivo_declarado);
        if declarado.is_file() && !arquivos.contains(&declarado) {
            arquivos.push(declarado);
        }
    }
    if arquivos.is_empty() && pacote.get("source").is_none_or(Value::is_null) {
        for acima in pasta.ancestors().skip(1).take(4) {
            arquivos = arquivos_de_licenca(acima);
            if !arquivos.is_empty() || acima.join(".git").exists() {
                break;
            }
        }
    }
    let versao = texto(pacote, "version");
    arquivos
        .iter()
        .filter_map(|arquivo| {
            let conteudo = std::fs::read(arquivo).ok()?;
            let nome_do_arquivo = arquivo.file_name()?.to_string_lossy().into_owned();
            textos.guardar(
                format!("{nome} {versao}: {nome_do_arquivo}"),
                &String::from_utf8_lossy(&conteudo),
            )
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Troca `${VAR:-padrão}` pelo valor da variável de ambiente (ou o padrão).
fn expandir(caminho: &str) -> String {
    let Some(resto) = caminho.strip_prefix("${") else {
        return caminho.to_string();
    };
    let Some((dentro, depois)) = resto.split_once('}') else {
        return caminho.to_string();
    };
    let (variavel, padrao) = dentro.split_once(":-").unwrap_or((dentro, ""));
    let valor = std::env::var(variavel)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| padrao.to_string());
    format!("{valor}{depois}")
}

/// Um texto do `outros.json`: um arquivo (relativo à raiz) ou, com `#cabecalho` no fim, só as
/// linhas `#| ` do cabeçalho (a licença dos pacotes de ícones que o "Gerar código" grava).
fn ler_texto_de_outro(raiz: &Path, especificacao: &str) -> Result<(String, String), String> {
    let (caminho, cabecalho) = match especificacao.strip_suffix("#cabecalho") {
        Some(c) => (c, true),
        None => (especificacao, false),
    };
    let caminho = expandir(caminho);
    let arquivo = raiz.join(&caminho);
    let conteudo = std::fs::read(&arquivo).map_err(|e| format!("{}: {e}", arquivo.display()))?;
    let conteudo = String::from_utf8_lossy(&conteudo).into_owned();
    let conteudo = if cabecalho {
        conteudo
            .lines()
            .filter_map(|l| l.strip_prefix("#|").map(|l| l.strip_prefix(' ').unwrap_or(l)))
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        conteudo
    };
    let nome = Path::new(&caminho)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or(caminho);
    Ok((nome, conteudo))
}

fn gerar(conferir: bool) -> Result<bool, String> {
    let raiz = raiz()?;
    let lista = cargo_json(&raiz, &["deny", "list", "--format", "json", "--layout", "crate"])?;
    let metadados = cargo_json(&raiz, &["metadata", "--format-version", "1", "--locked", "--offline"])?;
    let lista = lista.as_object().ok_or("o cargo deny list não devolveu um objeto")?;
    let pacotes = metadados
        .get("packages")
        .and_then(Value::as_array)
        .ok_or("o cargo metadata sem packages")?;
    let membros: BTreeSet<&str> = metadados
        .get("workspace_members")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let do_workspace: BTreeSet<String> = pacotes
        .iter()
        .filter(|p| {
            p.get("id")
                .and_then(Value::as_str)
                .is_some_and(|id| membros.contains(id))
        })
        .map(|p| texto(p, "name"))
        .collect();
    let mut por_nome: HashMap<(String, String), &Value> = HashMap::new();
    for pacote in pacotes {
        por_nome
            .entry((texto(pacote, "name"), texto(pacote, "version")))
            .or_insert(pacote);
    }

    let mut textos = Textos::default();
    let mut crates = Vec::new();
    let mut nomes_na_lista = BTreeSet::new();
    for (chave, valor) in lista {
        let mut partes = chave.splitn(3, ' ');
        let (Some(nome), Some(versao)) = (partes.next(), partes.next()) else {
            return Err(format!("chave inesperada no cargo deny list: {chave}"));
        };
        let fonte = partes.next().unwrap_or_default();
        nomes_na_lista.insert(nome.to_string());
        if do_workspace.contains(nome) {
            continue;
        }
        let licencas: Vec<&str> = valor
            .get("licenses")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let pacote = por_nome.get(&(nome.to_string(), versao.to_string())).copied();
        let declarada = pacote.map(|p| texto(p, "license")).unwrap_or_default();
        let licenca = if declarada.is_empty() {
            licencas.join(" AND ")
        } else {
            declarada
        };
        let endereco = pacote
            .map(|p| {
                let repositorio = texto(p, "repository");
                if repositorio.is_empty() {
                    texto(p, "homepage")
                } else {
                    repositorio
                }
            })
            .unwrap_or_default();
        let indices = pacote
            .map(|p| textos_do_crate(p, nome, &mut textos))
            .unwrap_or_default();
        let nota = if indices.is_empty() {
            format!(
                "o pacote não traz o arquivo da licença: o texto padrão de {licenca} está em https://spdx.org/licenses/"
            )
        } else {
            String::new()
        };
        crates.push(Componente {
            nome: nome.to_string(),
            versao: versao.to_string(),
            licenca,
            origem: origem(fonte),
            tipo: "crate".into(),
            endereco,
            nota,
            textos: indices,
        });
    }
    crates.sort_by(|a, b| (a.nome.to_lowercase(), &a.versao).cmp(&(b.nome.to_lowercase(), &b.versao)));

    // Os outros componentes: os que dependem de um crate só entram com ele no grafo.
    let outros_json = std::fs::read_to_string(raiz.join(OUTROS)).map_err(|e| format!("{OUTROS}: {e}"))?;
    let outros_json: Value = serde_json::from_str(&outros_json).map_err(|e| format!("{OUTROS}: {e}"))?;
    let mut outros = Vec::new();
    for item in outros_json
        .get("componentes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let condicao = texto(item, "quando_houver_o_crate");
        if !condicao.is_empty() && !nomes_na_lista.contains(&condicao) {
            continue;
        }
        let nome = texto(item, "nome");
        let mut indices = Vec::new();
        for especificacao in item
            .get("textos")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            let (arquivo, conteudo) = ler_texto_de_outro(&raiz, especificacao)?;
            indices.extend(textos.guardar(format!("{nome}: {arquivo}"), &conteudo));
        }
        outros.push(Componente {
            nome,
            versao: texto(item, "versao"),
            licenca: texto(item, "licenca"),
            origem: texto(item, "origem"),
            tipo: texto(item, "tipo"),
            endereco: texto(item, "endereco"),
            nota: texto(item, "nota"),
            textos: indices,
        });
    }

    let todos: Vec<&Componente> = outros.iter().chain(crates.iter()).collect();
    let tsv = gerar_a_lista(&todos);
    let txt = gerar_os_avisos(&outros, &crates, &textos);
    let mut iguais = true;
    for (caminho, conteudo) in [(LISTA, &tsv), (AVISOS, &txt)] {
        let arquivo = raiz.join(caminho);
        if conferir {
            let atual = std::fs::read_to_string(&arquivo)
                .unwrap_or_default()
                .replace("\r\n", "\n");
            if atual != *conteudo {
                eprintln!("{caminho} não é o gerado: rode `cargo run -p avisos-de-terceiros`");
                iguais = false;
            }
        } else {
            if let Some(pasta) = arquivo.parent() {
                std::fs::create_dir_all(pasta).map_err(|e| format!("{}: {e}", pasta.display()))?;
            }
            std::fs::write(&arquivo, conteudo).map_err(|e| format!("{}: {e}", arquivo.display()))?;
            println!("{caminho}: {} bytes", conteudo.len());
        }
    }
    let sem_texto = crates.iter().filter(|c| c.textos.is_empty()).count();
    println!(
        "{} crates, {} outros, {} textos de licença; {sem_texto} crates sem o arquivo da licença no pacote",
        crates.len(),
        outros.len(),
        textos.lista.len()
    );
    Ok(iguais)
}

fn gerar_a_lista(todos: &[&Componente]) -> String {
    let mut saida = String::from(
        "# Gerado por ferramentas/avisos-de-terceiros (TODO 9.5) a partir do Cargo.lock e de app/avisos/outros.json: não edite.\n# nome\tversão\tlicença\torigem\ttipo\n",
    );
    for c in todos {
        saida.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            campo(&c.nome),
            campo(&c.versao),
            campo(&c.licenca),
            campo(&c.origem),
            campo(&c.tipo)
        ));
    }
    saida
}

fn linha_do_componente(saida: &mut String, c: &Componente) {
    let versao = if c.versao.is_empty() {
        String::new()
    } else {
        format!(" {}", c.versao)
    };
    saida.push_str(&format!("- {}{versao} — {} — {}\n", c.nome, c.licenca, c.origem));
    if !c.endereco.is_empty() {
        saida.push_str(&format!("  {}\n", c.endereco));
    }
    if !c.nota.is_empty() {
        saida.push_str(&format!("  {}\n", c.nota));
    }
    if !c.textos.is_empty() {
        let refs: Vec<String> = c.textos.iter().map(|i| format!("[T{}]", i + 1)).collect();
        saida.push_str(&format!("  textos: {}\n", refs.join(" ")));
    }
}

fn gerar_os_avisos(outros: &[Componente], crates: &[Componente], textos: &Textos) -> String {
    let mut saida = String::new();
    saida.push_str("AVISOS DE TERCEIROS DO CONVERSA\n");
    saida.push_str("===============================\n\n");
    saida.push_str(
        "O Conversa (licença MIT, Projeto Conversa) leva os componentes abaixo, cada um com a licença\n\
         dele. Os textos das licenças estão no fim, cada texto igual uma vez só ([T1], [T2]...).\n\
         Gerado por ferramentas/avisos-de-terceiros a partir do Cargo.lock (cargo deny list, com as\n\
         plataformas do deny.toml) e de app/avisos/outros.json: não edite à mão.\n\n",
    );
    saida.push_str(&format!("BINÁRIOS E RECURSOS ({})\n", outros.len()));
    saida.push_str("--------------------\n\n");
    for c in outros {
        linha_do_componente(&mut saida, c);
    }
    saida.push_str(&format!("\nCRATES DO RUST ({})\n", crates.len()));
    saida.push_str("-----------------\n\n");
    for c in crates {
        linha_do_componente(&mut saida, c);
    }
    saida.push_str(&format!("\nTEXTOS DAS LICENÇAS ({})\n", textos.lista.len()));
    saida.push_str("----------------------\n");
    for (i, (titulo, texto)) in textos.lista.iter().enumerate() {
        saida.push_str(&format!("\n========== [T{}] {titulo} ==========\n\n{texto}\n", i + 1));
    }
    saida
}
