# Staged diff'te kişisel yol, token/anahtar kalıbı ve büyük ikili dosya arar.
$ErrorActionPreference = 'Stop'
$fail = $false

$files = git diff --cached --name-only --diff-filter=ACM
if (-not $files) { exit 0 }

$patterns = @(
  '(?i)[A-Z]:\\Users\\',
  '(?i)[A-Z]:\\(Claude|ObsidianVaults)\\',
  '(?i)/Users/[^/\s]+/',
  '(?i)(api[_-]?key|secret|token|passw(or)?d)\s*[:=]\s*["'']?[A-Za-z0-9_\-]{16,}',
  'ghp_[A-Za-z0-9]{20,}',
  'github_pat_[A-Za-z0-9_]{20,}',
  'sk-[A-Za-z0-9]{20,}',
  'AKIA[0-9A-Z]{16}',
  '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}'
)

foreach ($f in $files) {
  if ($f -eq 'scripts/precommit-check.ps1') { continue }
  $size = (Get-Item -LiteralPath $f).Length
  if ($size -gt 2MB -and $f -notmatch '\.(ttf|otf)$') {
    Write-Host "BUYUK DOSYA ($([int]($size/1MB)) MB): $f"; $fail = $true; continue
  }
  if ($f -match '\.(ttf|otf|png|ico|zip)$') { continue }
  $text = Get-Content -LiteralPath $f -Raw -ErrorAction SilentlyContinue
  if (-not $text) { continue }
  foreach ($p in $patterns) {
    if ($text -match $p) { Write-Host "ESLESME [$p] -> $f"; $fail = $true }
  }
}

if ($fail) { Write-Host 'Precommit kontrolu BASARISIZ.'; exit 1 }
Write-Host 'Precommit kontrolu temiz.'
exit 0
