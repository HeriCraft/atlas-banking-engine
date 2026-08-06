$ErrorActionPreference = "Stop"

Write-Host "=== Atlas Banking Engine Health Check ==="
Write-Host "Checking container status..."

$services = @("postgres", "redis", "redpanda", "atlas-core-ledger", "atlas-gateway-api", "atlas-portal-web", "redis-commander", "redpanda-console")
$all_healthy = $true

foreach ($service in $services) {
    # Get container ID based on the compose service label
    $container = docker ps -q --filter "label=com.docker.compose.service=$service"
    if ($container) {
        $health = docker inspect --format="{{if .State.Health}}{{.State.Health.Status}}{{else}}{{.State.Status}}{{end}}" $container
        Write-Host "[$service] Status: $health"
        if ($health -ne "healthy" -and $health -ne "running") {
            Write-Warning "[$service] is not healthy/running!"
            $all_healthy = $false
        }
    } else {
        Write-Warning "[$service] container not found!"
        $all_healthy = $false
    }
}

Write-Host "`nChecking exposed ports..."
$endpoints = @{
    "Redis Commander" = 8085
    "Redpanda Console" = 8086
    "Gateway API"      = 8080
    "Portal Web"       = 4200
}

foreach ($ep in $endpoints.GetEnumerator()) {
    $port = $ep.Value
    $name = $ep.Name
    try {
        $tcp = New-Object System.Net.Sockets.TcpClient
        $tcp.Connect("127.0.0.1", $port)
        if ($tcp.Connected) {
            Write-Host "[$name] Reachable on port $port"
            $tcp.Close()
        }
    } catch {
        Write-Warning "[$name] Unreachable on port $port"
        $all_healthy = $false
    }
}

if ($all_healthy) {
    Write-Host "`nAll systems GO! The environment is healthy." -ForegroundColor Green
} else {
    Write-Host "`nSome components are not healthy. Please review the warnings." -ForegroundColor Red
    exit 1
}
