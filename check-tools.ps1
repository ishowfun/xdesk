Get-ChildItem "C:\Users\ishowfun\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\" -ErrorAction SilentlyContinue
Write-Host "---"
Get-ChildItem "C:\Users\ishowfun\.cargo\" -ErrorAction SilentlyContinue
Write-Host "---"
[System.Environment]::GetEnvironmentVariable("PATH","User") -split ";"
Write-Host "---MACHINE---"
[System.Environment]::GetEnvironmentVariable("PATH","Machine") -split ";"
