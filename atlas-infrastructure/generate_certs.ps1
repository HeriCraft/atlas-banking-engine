$openssl = "C:\Program Files\Git\usr\bin\openssl.exe"
$outDir = "C:\Users\WINDOWS 11\Documents\Github\atlas-banking-engine\atlas-infrastructure\certs"

if (-not (Test-Path $outDir)) {
    New-Item -ItemType Directory -Force -Path $outDir | Out-Null
}

Set-Location $outDir

Write-Host "Generating CA..."
& $openssl req -x509 -newkey rsa:4096 -days 365 -nodes -keyout ca.key -out ca.crt -subj "/CN=Atlas Test CA"

Write-Host "Generating Server Certificate..."
& $openssl req -newkey rsa:4096 -nodes -keyout server.key -out server.csr -subj "/CN=localhost"
& $openssl x509 -req -in server.csr -CA ca.crt -CAkey ca.key -CAcreateserial -out server.crt -days 365

Write-Host "Generating Client Certificate..."
& $openssl req -newkey rsa:4096 -nodes -keyout client.key -out client.csr -subj "/CN=localhost"
& $openssl x509 -req -in client.csr -CA ca.crt -CAkey ca.key -CAcreateserial -out client.crt -days 365

Remove-Item *.csr
Write-Host "Certificates generated."
