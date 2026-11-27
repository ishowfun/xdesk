Get-Command rustup -ErrorAction SilentlyContinue
Get-ChildItem "$env:USERPROFILE" -Filter "rustup*" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 10 FullName
Get-ChildItem "C:\Program Files" -Filter "rustup*" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 5 FullName
[System.Environment]::GetEnvironmentVariable("PATH", "User") -split ";" | Where-Object { $_ -match "rust|cargo" }
[System.Environment]::GetEnvironmentVariable("PATH", "Machine") -split ";" | Where-Object { $_ -match "rust|cargo" }
