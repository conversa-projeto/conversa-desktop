# Qualidade automática do workspace (TODO 1.3, FC-102): formatação, clippy, testes e cargo-deny, os
# comandos do CLAUDE.md ("Build e testes"). Roda todos os passos, mesmo depois de uma falha, para
# mostrar tudo o que falhou de uma vez, e sai com o código 1 se algum falhou.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File ferramentas\verificar.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File ferramentas\verificar.ps1 -Parar   # para no 1º erro
#
# - Os testes de tela do app rodam sem janela (o `app()` do Aylis).
# - Os testes do Aylis não rodam aqui: a junção app\.aylis fica fora do workspace (`exclude` no
#   Cargo.toml), e eles só rodam quando o Aylis muda (doc 09 §1.5).
# - Para ver a janela num teste manual, um agente usa a captura do AYLIS_SNAPSHOT do build `dev`
#   (o `ui_snapshot` do McpServer é a IR-28, ainda sem commit) e, com a IDE do Aylis aberta pelo MCP,
#   o `app_command` {"cmd": "tree"} para ler a tela do app rodando.
# - Disco: o C: já chegou a menos de 1 GB. Abaixo de 1 GB livre o script não começa; abaixo de 10 GB,
#   avisa (limpar os caches de build: `cargo clean`).

param([switch]$Parar)

$Raiz = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
Set-Location $Raiz

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host 'cargo não encontrado no PATH (instale o Rust pelo rustup: README, "Como compilar").' -ForegroundColor Red
    exit 1
}

$Unidade = (Get-Item $Raiz).PSDrive
$LivreGB = [math]::Round($Unidade.Free / 1GB, 1)
if ($LivreGB -lt 1) {
    Write-Host "Só $LivreGB GB livres em $($Unidade.Name): — abaixo de 1 GB o build pode corromper o target. Libere espaço antes." -ForegroundColor Red
    exit 1
}
if ($LivreGB -lt 10) {
    Write-Host "Atenção: $LivreGB GB livres em $($Unidade.Name): (abaixo de 10 GB, limpe os caches de build)." -ForegroundColor Yellow
}

$Passos = @(
    @{ Nome = 'Formatação (cargo fmt --check)'; Argumentos = @('fmt', '--check') },
    @{ Nome = 'Clippy, com aviso valendo como erro'; Argumentos = @('clippy', '--workspace', '--all-targets', '--', '-D', 'warnings') },
    # FC-114 (TODO 1.16): o código de produção (só as bibliotecas e os executáveis; os testes ficam
    # de fora) sem unwrap, expect nem panic. A invariante comentada leva um
    # `#[allow(clippy::expect_used, reason = "invariante: ...")]`.
    @{ Nome = 'Produção sem unwrap, expect nem panic (clippy)'; Argumentos = @('clippy', '--workspace', '--lib', '--bins', '--', '-D', 'clippy::unwrap_used', '-D', 'clippy::expect_used', '-D', 'clippy::panic', '-D', 'clippy::todo', '-D', 'clippy::unimplemented') },
    @{ Nome = 'Testes do workspace (as telas sem janela)'; Argumentos = @('test', '--workspace') },
    @{ Nome = 'Licenças, origens e avisos de segurança (cargo deny)'; Argumentos = @('deny', 'check') }
)

$Falhas = @()
$Inicio = Get-Date
foreach ($Passo in $Passos) {
    Write-Host ''
    Write-Host "== $($Passo.Nome)" -ForegroundColor Cyan
    $Comeco = Get-Date
    & cargo @($Passo.Argumentos)
    $Codigo = $LASTEXITCODE
    $Segundos = [math]::Round(((Get-Date) - $Comeco).TotalSeconds)
    if ($Codigo -eq 0) {
        Write-Host "   ok ($Segundos s)" -ForegroundColor Green
    } else {
        Write-Host "   FALHOU (código $Codigo, $Segundos s)" -ForegroundColor Red
        $Falhas += $Passo.Nome
        if ($Parar) { break }
    }
}

$Total = [math]::Round(((Get-Date) - $Inicio).TotalSeconds)
Write-Host ''
if ($Falhas.Count -gt 0) {
    Write-Host "Falhou ($Total s): $($Falhas -join '; ')" -ForegroundColor Red
    exit 1
}
Write-Host "Tudo certo ($Total s)." -ForegroundColor Green
exit 0
