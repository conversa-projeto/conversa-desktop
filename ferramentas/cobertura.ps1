# Mede a cobertura do núcleo (TODO Q.1, FC-950): a instrumentação do próprio rustc
# (`-C instrument-coverage`) e o `llvm-profdata`/`llvm-cov` do LLVM já instalado no computador, da
# mesma versão maior do LLVM do rustc (o formato dos perfis muda entre versões). Nada é instalado.
#
# Uso, na raiz do workspace:
#   powershell -NoProfile -ExecutionPolicy Bypass -File ferramentas\cobertura.ps1
#   ... -Llvm 'C:\outro\LLVM\bin'   (outro lugar do LLVM)
#   ... -Limpar                      (apaga o target da cobertura no fim: ele não serve ao build normal)
#
# Mede os crates do núcleo e o gerenciador de chamadas (o `conversa-chamada`, desde a junção da
# rodada 5 de 2026-11-15; sem o app, que é a tela, e sem o `conversa-testes`, que é apoio de
# teste), com os testes de unidade e os de `tests/`; os `--ignored` (o servidor de desenvolvimento)
# ficam de fora. O relatório conta só os fontes de `crates/*/src`: os testes de unidade dentro
# deles também entram (o costume do `llvm-cov`). Sai com 1 se algo falhar.

param(
    [string]$Llvm = 'C:\Program Files\LLVM\bin',
    [switch]$Limpar
)

$ErrorActionPreference = 'Stop'
$Raiz = Split-Path -Parent $PSScriptRoot
$Alvo = Join-Path $Raiz 'target\cobertura'
$Perfis = Join-Path $Alvo 'perfis'
$Dados = Join-Path $Alvo 'conversa.profdata'
$Crates = @(
    'conversa-modelo',
    'conversa-registro',
    'conversa-rede',
    'conversa-banco',
    'conversa-sessao',
    'conversa-dados',
    'conversa-sistema',
    # O gerenciador de chamadas (6.2): a meta do Q.1 vale para ele também.
    'conversa-chamada'
)

$Profdata = Join-Path $Llvm 'llvm-profdata.exe'
$Cov = Join-Path $Llvm 'llvm-cov.exe'
foreach ($Ferramenta in @($Profdata, $Cov)) {
    if (-not (Test-Path $Ferramenta)) {
        Write-Host "Falta $Ferramenta (o LLVM; outro lugar: -Llvm)." -ForegroundColor Red
        exit 1
    }
}
$DoRustc = ((& rustc -vV) | Select-String 'LLVM version: (\d+)').Matches[0].Groups[1].Value
$DoLlvm = ((& $Profdata --version) | Select-String 'LLVM version (\d+)').Matches[0].Groups[1].Value
if ($DoRustc -ne $DoLlvm) {
    Write-Host "O rustc usa o LLVM ${DoRustc} e o de ${Llvm} é o ${DoLlvm}: os perfis não se leem." -ForegroundColor Red
    exit 1
}

Push-Location $Raiz
try {
    if (Test-Path $Perfis) {
        Remove-Item -Recurse -Force $Perfis
    }
    New-Item -ItemType Directory -Force $Perfis | Out-Null

    $env:RUSTFLAGS = '-C instrument-coverage'
    $env:LLVM_PROFILE_FILE = Join-Path $Perfis 'conversa-%p-%m.profraw'
    $Pacotes = @()
    foreach ($Crate in $Crates) {
        $Pacotes += @('-p', $Crate)
    }

    Write-Host '== Testes instrumentados' -ForegroundColor Cyan
    & cargo test --target-dir $Alvo @Pacotes
    if ($LASTEXITCODE -ne 0) {
        Write-Host 'Algum teste falhou: a cobertura não foi medida.' -ForegroundColor Red
        exit 1
    }

    # Os executáveis dos testes: o mapa da cobertura fica dentro de cada um. O cargo escreve o
    # "Finished" no stderr, e o PowerShell 5.1 com 'Stop' toma o stderr redirecionado por erro.
    $ErrorActionPreference = 'Continue'
    $Saida = & cargo test --target-dir $Alvo @Pacotes --no-run --message-format=json 2>$null
    $ErrorActionPreference = 'Stop'
    $Executaveis = @()
    foreach ($Linha in $Saida) {
        if (-not $Linha.StartsWith('{')) { continue }
        $Item = $Linha | ConvertFrom-Json
        if ($Item.reason -eq 'compiler-artifact' -and $Item.executable -and $Item.profile.test) {
            $Executaveis += $Item.executable
        }
    }
    if ($Executaveis.Count -eq 0) {
        Write-Host 'Nenhum executável de teste encontrado.' -ForegroundColor Red
        exit 1
    }

    Write-Host '== Juntando os perfis' -ForegroundColor Cyan
    # Um perfil por processo (os testes que abrem o próprio executável somam centenas): a lista vai
    # num arquivo, porque na linha de comando passa do limite do Windows.
    $Lista = Join-Path $Alvo 'perfis.txt'
    [IO.File]::WriteAllLines($Lista, [string[]](Get-ChildItem $Perfis -Filter '*.profraw').FullName)
    & $Profdata merge -sparse "--input-files=$Lista" -o $Dados
    if ($LASTEXITCODE -ne 0) {
        exit 1
    }

    $Objetos = @($Executaveis[0])
    foreach ($Executavel in ($Executaveis | Select-Object -Skip 1)) {
        $Objetos += @('--object', $Executavel)
    }
    # Só os fontes do núcleo: fora as dependências, o Rust, o Aylis, o apoio de teste e os `tests/`.
    # As duas barras: os fontes do Rust chegam com o caminho misturado (`lib\rustlib/src/...`).
    $Ignorar = '([\\/]cargo[\\/]registry[\\/]|[\\/]rustc[\\/]|[\\/]rustlib[\\/]|aylis-conversa|[\\/]conversa-testes[\\/]|[\\/]tests[\\/]|[\\/]examples[\\/]|[\\/]app[\\/])'

    Write-Host "== Cobertura ($($Executaveis.Count) executáveis de teste)" -ForegroundColor Cyan
    & $Cov report --instr-profile $Dados --ignore-filename-regex $Ignorar @Objetos
    if ($LASTEXITCODE -ne 0) {
        exit 1
    }
}
finally {
    Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
    Remove-Item Env:LLVM_PROFILE_FILE -ErrorAction SilentlyContinue
    Pop-Location
}

if ($Limpar) {
    Remove-Item -Recurse -Force $Alvo
    Write-Host "Apagado: $Alvo" -ForegroundColor DarkGray
}
exit 0
