# Protótipo P3 (TODO 0.7): baixa a libwebrtc pré-compilada da LiveKit para o cache do repositório
# (.cache\livekit-webrtc\, fora do git), confere o SHA-256 e extrai. O build chega a ela pelo
# LK_CUSTOM_WEBRTC do .cargo\config.toml desta pasta; sem o cache, o build.rs do webrtc-sys baixaria
# o mesmo arquivo sem conferir nada.
#
#   powershell -ExecutionPolicy Bypass -File ferramentas\prototipo-midia\baixar-webrtc.ps1
#
# A versão segue o WEBRTC_TAG do webrtc-sys-build (0.3.21: webrtc-a545de4). O SHA-256 é o "digest"
# que a própria release publica no GitHub (api.github.com/repos/livekit/rust-sdks/releases/tags/<tag>).

$ErrorActionPreference = 'Stop'
$Tag = 'webrtc-a545de4'
$Triplo = 'win-x64-release'
$Arquivo = "webrtc-$Triplo.zip"
$Sha256 = '862403FCB248C7D8803487E4C22B8821C6130E89100CB9C69BE95EF45FF46146'
$Url = "https://github.com/livekit/rust-sdks/releases/download/$Tag/$Arquivo"

$Raiz = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$Cache = Join-Path $Raiz ".cache\livekit-webrtc\$Tag"
$Zip = Join-Path $Cache $Arquivo
$Destino = Join-Path $Cache $Triplo
$Marca = Join-Path $Destino '.sha256-conferido'

if (Test-Path $Marca) {
    "já extraída e conferida: $Destino"
    return
}
if (Test-Path $Destino) {
    throw "$Destino existe sem a marca da conferência (o build.rs baixou sozinho?). Apague a pasta e rode de novo."
}

New-Item -ItemType Directory -Force $Cache | Out-Null
$baixar = -not (Test-Path $Zip)
if (-not $baixar -and (Get-FileHash $Zip -Algorithm SHA256).Hash -ne $Sha256) { $baixar = $true }
if ($baixar) {
    "baixando $Url"
    & curl.exe --fail --location --silent --show-error --output $Zip $Url
    if ($LASTEXITCODE -ne 0) { throw "curl falhou (código $LASTEXITCODE)" }
}
$hash = (Get-FileHash $Zip -Algorithm SHA256).Hash
if ($hash -ne $Sha256) {
    Remove-Item $Zip
    throw "SHA-256 não confere: $hash (esperado $Sha256); o arquivo foi apagado"
}
"SHA-256 confere: $hash ($([math]::Round((Get-Item $Zip).Length / 1MB, 1)) MB)"

$Temp = Join-Path $Cache '.extraindo'
if (Test-Path $Temp) { Remove-Item -Recurse -Force $Temp }
New-Item -ItemType Directory $Temp | Out-Null
& tar.exe -xf $Zip -C $Temp
if ($LASTEXITCODE -ne 0) { throw "tar falhou (código $LASTEXITCODE)" }
Move-Item (Join-Path $Temp $Triplo) $Destino
Remove-Item -Recurse -Force $Temp
Set-Content -Path $Marca -Value "$Arquivo $hash" -Encoding ASCII
"extraída: $Destino"
