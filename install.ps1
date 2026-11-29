# Installs this repository's Claude Code skills and agents into a git repository, from
# this repository's files on GitHub. Nothing is installed outside that
# repository. The Windows counterpart of install.sh.
#
#   irm https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/main/install.ps1 | iex
#   powershell -ExecutionPolicy Bypass -File install.ps1 [-Ref <git ref>] [-Repo <path>]
#
# Installs into <repo>\.claude\skills\:
#   mdbook-base\            the skill
#   mdbook-runbooks\        the skill, plus bin\runbook.exe
#   mdbook-os-shells\       the skill
#   mdbook-steps\           the skill
#   mdbook-expected\        the skill
#   mdbook-source\          the skill
#   mdbook-manual-tests\    the skill, plus bin\manual-tests.exe
#   mdbook-manual-tests-clear-history\   the skill
#
# and into <repo>\.claude\agents\:
#   mdbook-manual-tests-checker.md
#
# Each bin\ directory gets its own .gitignore, so the binaries are never
# committed. Skill and agent files are overwritten with the versions at <ref>.
#
# Options (or environment variables, which also work with `irm | iex`):
#   -Ref <git ref>   branch, tag or commit of mdbook-llm-tools to install from
#                    (MDBOOK_LLM_TOOLS_REF, default: main)
#   -Repo <path>     the git repository to install into (MDBOOK_LLM_TOOLS_REPO,
#                    default: the repository containing the current directory)
#
# MDBOOK_LLM_TOOLS_BASE_URL replaces
# https://raw.githubusercontent.com/TonyMarkham/mdbook-llm-tools/<ref>, for a
# mirror or for testing against a local copy (a file:/// URL works).
#
# Runs on Windows PowerShell 5.1 and PowerShell 7. A failure throws rather than
# exits, so a failed `irm | iex` install never closes the user's shell.

param(
    [string]$Ref = $(if ($env:MDBOOK_LLM_TOOLS_REF) { $env:MDBOOK_LLM_TOOLS_REF } else { "main" }),
    [string]$Repo = $(if ($env:MDBOOK_LLM_TOOLS_REPO) { $env:MDBOOK_LLM_TOOLS_REPO } else { "." }),
    [switch]$Help
)

$ErrorActionPreference = "Stop"

$SourceRepo = "TonyMarkham/mdbook-llm-tools"
$SkillsDir = ".claude/skills"
$AgentsDir = ".claude/agents"
# Each binary, with the skill whose bin\ directory it goes in.
$Binaries = @(
    @{ Name = "runbook"; Skill = "mdbook-runbooks" }
    @{ Name = "manual-tests"; Skill = "mdbook-manual-tests" }
)
$Target = "x86_64-pc-windows-gnu"
$DownloadAttempts = 3

# Every file of every skill, relative to skills/ in this repository. Raw GitHub
# URLs cannot list a directory, so a file missing here is not installed. Keep
# this list the same as SKILL_FILES in install.sh.
$SkillFiles = @(
    "mdbook-base/SKILL.md"
    "mdbook-base/assets/book.toml"
    "mdbook-base/assets/layout.css"
    "mdbook-runbooks/SKILL.md"
    "mdbook-runbooks/reference/authoring.md"
    "mdbook-runbooks/assets/book.toml"
    "mdbook-runbooks/assets/runbook-contexts.json"
    "mdbook-runbooks/assets/runbook.css"
    "mdbook-runbooks/assets/runbook.js"
    "mdbook-os-shells/SKILL.md"
    "mdbook-os-shells/assets/os-shells.css"
    "mdbook-os-shells/assets/os-shells.js"
    "mdbook-os-shells/assets/highlight.js"
    "mdbook-os-shells/assets/icons/linux.svg"
    "mdbook-os-shells/assets/icons/macos.svg"
    "mdbook-os-shells/assets/icons/windows.svg"
    "mdbook-steps/SKILL.md"
    "mdbook-steps/assets/steps.css"
    "mdbook-steps/assets/steps.js"
    "mdbook-expected/SKILL.md"
    "mdbook-expected/assets/expected.css"
    "mdbook-expected/assets/expected.js"
    "mdbook-source/SKILL.md"
    "mdbook-source/assets/source.css"
    "mdbook-source/assets/source.js"
    "mdbook-manual-tests/SKILL.md"
    "mdbook-manual-tests/reference/conventions.md"
    "mdbook-manual-tests-clear-history/SKILL.md"
)

# Every agent, relative to agents/ in this repository. Keep this list the same
# as AGENT_FILES in install.sh.
$AgentFiles = @(
    "mdbook-manual-tests-checker.md"
)

function Fail([string]$Message) {
    throw "FAIL: install mdbook-llm-tools: $Message"
}

# Turns a path written with forward slashes into one for this platform.
function ConvertTo-LocalPath([string]$Path) {
    return $Path.Replace("/", [IO.Path]::DirectorySeparatorChar)
}

# Downloads one URL to a file, retrying a failed attempt. WebClient is used
# rather than Invoke-WebRequest because it also reads file:/// URLs, in both
# Windows PowerShell and PowerShell 7.
function Save-Url([string]$Url, [string]$Destination) {
    $client = New-Object System.Net.WebClient
    try {
        for ($attempt = 1; ; $attempt++) {
            try {
                $client.DownloadFile($Url, $Destination)
                return
            } catch {
                if ($attempt -ge $DownloadAttempts) {
                    throw
                }
                Start-Sleep -Seconds 1
            }
        }
    } finally {
        $client.Dispose()
    }
}

# Runs a native command with $ErrorActionPreference relaxed. Windows PowerShell
# 5.1 otherwise turns anything the command writes to stderr into a terminating
# error, even when that stream is redirected. The caller reads $LASTEXITCODE.
function Invoke-Native([scriptblock]$Command) {
    $previous = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        & $Command
    } finally {
        $ErrorActionPreference = $previous
    }
}

if ($Help) {
    Write-Host @"
usage: install.ps1 [-Ref <git ref>] [-Repo <path>]

  -Ref <git ref>   branch, tag or commit of mdbook-llm-tools to install from (default: main)
  -Repo <path>     git repository to install into (default: the current one)

Installs the mdbook-base, mdbook-runbooks, mdbook-os-shells, mdbook-steps,
mdbook-expected, mdbook-source, mdbook-manual-tests and
mdbook-manual-tests-clear-history skills into <repo>\.claude\skills\, and the
mdbook-manual-tests-checker agent into <repo>\.claude\agents\.
"@
    return
}

$BaseUrl = if ($env:MDBOOK_LLM_TOOLS_BASE_URL) {
    $env:MDBOOK_LLM_TOOLS_BASE_URL.TrimEnd("/")
} else {
    "https://raw.githubusercontent.com/$SourceRepo/$Ref"
}

if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Fail "needs git to find the repository to install into."
}

$RepoRoot = Invoke-Native { & git -C $Repo rev-parse --show-toplevel 2>$null }
if ($LASTEXITCODE -ne 0 -or -not $RepoRoot) {
    Fail "'$Repo' is not inside a git repository; run this from your repository or pass -Repo <path>."
}
$RepoRoot = ConvertTo-LocalPath ([string]$RepoRoot).Trim()

# Only an x86_64 Windows binary is published.
if ($env:PROCESSOR_ARCHITECTURE -ne "AMD64") {
    Fail "no binary for Windows on '$($env:PROCESSOR_ARCHITECTURE)'; install.ps1 supports Windows on x86_64 only."
}

# GitHub refuses TLS 1.0 and 1.1, which Windows PowerShell 5.1 may still default to.
if ($PSVersionTable.PSVersion.Major -lt 6) {
    [Net.ServicePointManager]::SecurityProtocol =
        [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
}

$TempDir = Join-Path ([IO.Path]::GetTempPath()) ("mdbook-llm-tools-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TempDir | Out-Null

try {
    # Download everything first, so a failed download leaves the repository as it was.
    foreach ($file in $SkillFiles) {
        $url = "$BaseUrl/skills/$file"
        $destination = Join-Path $TempDir (ConvertTo-LocalPath "skills/$file")
        New-Item -ItemType Directory -Force -Path (Split-Path $destination) | Out-Null
        Write-Host "  downloading $url"
        try {
            Save-Url $url $destination
        } catch {
            Fail "could not download $url; check that '$Ref' exists and has skills/$file."
        }
    }

    New-Item -ItemType Directory -Force -Path (Join-Path $TempDir "agents") | Out-Null
    foreach ($file in $AgentFiles) {
        $url = "$BaseUrl/agents/$file"
        $destination = Join-Path $TempDir (ConvertTo-LocalPath "agents/$file")
        Write-Host "  downloading $url"
        try {
            Save-Url $url $destination
        } catch {
            Fail "could not download $url; check that '$Ref' exists and has agents/$file."
        }
    }

    New-Item -ItemType Directory -Force -Path (Join-Path $TempDir "bin") | Out-Null
    foreach ($binary in $Binaries) {
        $name = $binary.Name
        $binaryUrl = "$BaseUrl/dist/$name-$Target.exe"
        $downloadedBinary = Join-Path $TempDir (ConvertTo-LocalPath "bin/$name.exe")
        Write-Host "  downloading $binaryUrl"
        try {
            Save-Url $binaryUrl $downloadedBinary
        } catch {
            Fail "could not download $binaryUrl; check that '$Ref' exists and has dist/$name-$Target.exe."
        }

        $ranOk = $true
        try {
            Invoke-Native { & $downloadedBinary --help *> $null }
        } catch {
            $ranOk = $false
        }
        if (-not $ranOk -or $LASTEXITCODE -ne 0) {
            Fail "the downloaded $name binary does not run on this machine; it may be incomplete or blocked by antivirus."
        }
    }

    # Install the skill files.
    foreach ($file in $SkillFiles) {
        $source = Join-Path $TempDir (ConvertTo-LocalPath "skills/$file")
        $destination = Join-Path $RepoRoot (ConvertTo-LocalPath "$SkillsDir/$file")
        try {
            New-Item -ItemType Directory -Force -Path (Split-Path $destination) | Out-Null
            Copy-Item -Force -Path $source -Destination $destination
        } catch {
            Fail "could not write $destination."
        }
    }

    # Install the agents.
    foreach ($file in $AgentFiles) {
        $source = Join-Path $TempDir (ConvertTo-LocalPath "agents/$file")
        $destination = Join-Path $RepoRoot (ConvertTo-LocalPath "$AgentsDir/$file")
        try {
            New-Item -ItemType Directory -Force -Path (Split-Path $destination) | Out-Null
            Copy-Item -Force -Path $source -Destination $destination
        } catch {
            Fail "could not write $destination."
        }
    }

    # Install the binaries, kept out of the repository's history.
    foreach ($binary in $Binaries) {
        $name = "$($binary.Name).exe"
        $downloadedBinary = Join-Path $TempDir (ConvertTo-LocalPath "bin/$name")
        $binDir = Join-Path $RepoRoot (ConvertTo-LocalPath "$SkillsDir/$($binary.Skill)/bin")
        try {
            New-Item -ItemType Directory -Force -Path $binDir | Out-Null
        } catch {
            Fail "could not create $binDir."
        }

        $gitignore = Join-Path $binDir ".gitignore"
        if (-not (Test-Path $gitignore)) {
            try {
                [IO.File]::WriteAllText($gitignore, "*`n")
            } catch {
                Fail "could not write $gitignore."
            }
        }

        # Copy next to the destination first, so the final rename never leaves a
        # half-written binary in place.
        $staged = Join-Path $binDir ".$name.tmp"
        $installed = Join-Path $binDir $name
        try {
            Copy-Item -Force -Path $downloadedBinary -Destination $staged
        } catch {
            Fail "could not write to $binDir."
        }
        try {
            Move-Item -Force -Path $staged -Destination $installed
        } catch {
            Remove-Item -Force -Path $staged -ErrorAction SilentlyContinue
            Fail "could not move the binary into place at $installed; close anything running it and rerun."
        }
    }

    Write-Host "PASS: installed mdbook-base, mdbook-runbooks, mdbook-os-shells, mdbook-steps, mdbook-expected, mdbook-source, mdbook-manual-tests and mdbook-manual-tests-clear-history to $(Join-Path $RepoRoot (ConvertTo-LocalPath $SkillsDir)), and mdbook-manual-tests-checker to $(Join-Path $RepoRoot (ConvertTo-LocalPath $AgentsDir))" -ForegroundColor Green
} finally {
    Remove-Item -Recurse -Force -Path $TempDir -ErrorAction SilentlyContinue
}
