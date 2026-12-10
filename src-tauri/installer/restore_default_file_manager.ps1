# ============================================================================
# restore_default_file_manager.ps1
# ============================================================================
# Restores the Windows built-in File Explorer as the default shell handler
# when FluxFile is uninstalled while it still owns that role.
#
# Why this script exists
# ----------------------
# The default file manager takeover is a PER-USER registry override:
#
#   HKCU\Software\Classes\Folder\shell\open
#   HKCU\Software\Classes\Folder\shell\explore
#   HKCU\Software\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}
#
# The launcher that serves those commands lives in
# %LOCALAPPDATA%\FluxFile\fluxfile-launcher.exe and is deployed at RUNTIME by
# the application (src-tauri/src/default_file_manager/launcher.rs), NOT by the
# NSIS installer. The uninstaller therefore has to undo BOTH the registry
# override and the launcher deployment. If it only removes the files, Windows
# keeps dispatching folder opens to a binary that no longer exists and the
# built-in File Explorer stops working (the shell then tries to start a
# missing launcher and silently does nothing).
#
# Why this is not a plain "DeleteRegKey" in the NSIS script
# ----------------------------------------------------------
# The installer runs with installMode = perMachine, so the uninstaller runs
# ELEVATED and its HKEY_CURRENT_USER belongs to the administrator, not to the
# user who installed FluxFile. The override lives in the *installing user's*
# hive, so this script resolves that user's SID and writes into
# HKEY_USERS\<SID> instead. Writing to the wrong hive silently does nothing
# while the user's shell stays broken - which is exactly the bug this script
# is here to fix.
#
# Restore strategy (mirrors disable_default_file_manager in
# src-tauri/src/default_file_manager.rs):
#   1. Resolve the interactive console user (SID + profile directory).
#   2. For each of the three registry roots, check whether its command key
#      still points at a FluxFile launcher (current or legacy product name).
#      Roots that are NOT owned by FluxFile are left untouched.
#   3. When a root is owned:
#        - if the registry snapshot written at takeover time is usable and it
#          recorded that the key did not exist before, delete the key tree so
#          the HKLM values (Explorer.exe + DelegateExecute) apply again;
#        - if the snapshot recorded that the key DID exist before, recreate it
#          with the recorded values, so the user's own previous handler comes
#          back instead of Explorer;
#        - without a usable snapshot, delete the key tree (the safe fallback:
#          Explorer is the Windows default anyway).
#   4. Remove the launcher deployment (launcher executable, launch target,
#      registry snapshot) from the current and the legacy data directories.
#
# Exit code: 0 = finished (with or without anything to restore), 1 = error.
#
# IMPORTANT: keep this file pure ASCII. It is executed by Windows PowerShell
# 5.1 through the NSIS uninstaller, and a non-ASCII byte would be decoded
# with the system ANSI code page.
# ============================================================================

param(
    [string]$OutFile = ''
)

$ErrorActionPreference = 'Continue'

# --- constants (must stay in sync with the Rust side) ---------------------
# src-tauri/default-file-manager-common/src/lib.rs
# src-tauri/src/windows_installation.rs
$DataDirName = 'FluxFile'
$LegacyDataDirName = 'Sigma File Manager'
$LauncherFileName = 'fluxfile-launcher.exe'
$LegacyLauncherFileName = 'sigma-file-manager-launcher.exe'
$LaunchTargetFileName = 'launch-target.txt'
$SnapshotFileName = 'registry-snapshot.json'
$LegacySnapshotFileName = 'default-file-manager-registry-backup.json'
$SnapshotVersion = 1

$RegistryRoots = @(
    'SOFTWARE\Classes\Folder\shell\open',
    'SOFTWARE\Classes\Folder\shell\explore',
    'SOFTWARE\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}'
)

$CommandKeys = @(
    'SOFTWARE\Classes\Folder\shell\open\command',
    'SOFTWARE\Classes\Folder\shell\explore\command',
    'SOFTWARE\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}\shell\opennewwindow\command'
)

$Status = 'no-op'
$UserSid = ''
$UserProfile = ''
$OfflineHiveName = ''
$OfflineHiveLoaded = $false
$RestoredRoots = @()
$RemovedLauncherPaths = @()
$RemovedCommandKeys = @()

function Write-Status {
    param([string]$Message)
    Write-Host "==> [restore-dfm] $Message"
}

function Write-SummaryLine {
    param([string]$Key, [string]$Value)
    if ($OutFile -ne '') {
        Add-Content -Path $OutFile -Value ("{0}={1}" -f $Key, $Value) -Encoding ASCII -Force
    }
}

# ---------------------------------------------------------------------------
# User resolution
# ---------------------------------------------------------------------------

function Get-ProfileBySid {
    param([string]$Sid)

    $keyPath = "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList\$Sid"
    if (-not (Test-Path $keyPath)) {
        $keyPath = "HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows NT\CurrentVersion\ProfileList\$Sid"
    }
    if (Test-Path $keyPath) {
        return (Get-ItemProperty $keyPath -ErrorAction Stop).ProfileImagePath
    }
    return $null
}

function Get-SidFromAccount {
    param([string]$Domain, [string]$User)

    try {
        $account = New-Object System.Security.Principal.NTAccount($Domain, $User)
        return $account.Translate([System.Security.Principal.SecurityIdentifier]).Value
    } catch {
        return $null
    }
}

function Get-CurrentUserSid {
    try {
        $identity = [System.Security.Principal.WindowsIdentity]::GetCurrent()
        return $identity.User.Value
    } catch {
        return $null
    }
}

function Resolve-InteractiveUser {
    # Strategy 1: Win32_LoggedOnUser (LogonType=2 = interactive console session).
    # This is the same strategy the Focus Sync installer already uses to
    # recover the original user's AppData from an elevated context.
    try {
        # The WQL filter ("LogonType=2") is rejected with "invalid query" on
        # some localized systems, so filter in PowerShell instead.
        $loggedOn = Get-CimInstance -ClassName Win32_LoggedOnUser -ErrorAction Stop |
            Where-Object { $_.LogonType -eq 2 } |
            Select-Object -First 1
        if ($loggedOn -and $loggedOn.Antecedent) {
            if ($loggedOn.Antecedent -match 'Sid="(S-1-[0-9-]+)"') {
                $sid = $matches[1]
                $profile = Get-ProfileBySid -Sid $sid
                if ($profile) {
                    return @{ Sid = $sid; Profile = $profile; Method = 'Win32_LoggedOnUser' }
                }
                Write-Status "Strategy 1: SID $sid has no ProfileImagePath"
            }
        }
    } catch {
        Write-Status "Strategy 1 failed: $($_.Exception.Message)"
    }

    # Strategy 2: owner of the interactive explorer.exe process.
    try {
        $explorer = Get-CimInstance -ClassName Win32_Process -Filter "Name='explorer.exe'" -ErrorAction Stop |
            Select-Object -First 1
        if ($explorer) {
            $owner = Invoke-CimMethod -InputObject $explorer -MethodName GetOwner -ErrorAction Stop
            if ($owner -and $owner.User) {
                $sid = Get-SidFromAccount -Domain $owner.Domain -User $owner.User
                if ($sid) {
                    $profile = Get-ProfileBySid -Sid $sid
                    if ($profile) {
                        return @{ Sid = $sid; Profile = $profile; Method = 'explorer-GetOwner' }
                    }
                    Write-Status "Strategy 2: SID $sid has no ProfileImagePath"
                }
            }
        }
    } catch {
        Write-Status "Strategy 2 failed: $($_.Exception.Message)"
    }

    # Strategy 3: the user running the uninstaller. Correct whenever the
    # administrator uninstalling FluxFile is the same user who installed it.
    $sid = Get-CurrentUserSid
    if ($sid) {
        $profile = Get-ProfileBySid -Sid $sid
        if ($profile) {
            return @{ Sid = $sid; Profile = $profile; Method = 'current-process-user' }
        }
    }

    return $null
}

# ---------------------------------------------------------------------------
# Registry access
# ---------------------------------------------------------------------------

function Open-UsersHive {
    try {
        return [Microsoft.Win32.RegistryKey]::OpenBaseKey(
            [Microsoft.Win32.RegistryHive]::Users,
            [Microsoft.Win32.RegistryView]::Default)
    } catch {
        Write-Status "Failed to open HKEY_USERS: $($_.Exception.Message)"
        return $null
    }
}

function Open-UserHive {
    param([string]$Sid, [string]$Profile)

    $users = Open-UsersHive
    if ($null -eq $users) {
        return $null
    }

    $hive = $null
    try {
        $hive = $users.OpenSubKey($Sid, $true)
    } catch {
        $hive = $null
    }

    if ($null -ne $hive) {
        return $hive
    }

    # The user is logged off, so their hive is not mounted. Load the offline
    # copy of NTUSER.DAT, patch it, and unload it again.
    if ($Profile -ne '') {
        $ntUserDat = Join-Path $Profile 'NTUSER.DAT'
        if (Test-Path $ntUserDat) {
            Write-Status "Hive for $Sid is not loaded; loading the offline copy from $ntUserDat"
            & reg.exe load $OfflineHiveName $ntUserDat 2>&1 | Out-Null
            if ($LASTEXITCODE -eq 0) {
                $script:OfflineHiveLoaded = $true
                try {
                    $hive = $users.OpenSubKey($OfflineHiveName, $true)
                } catch {
                    $hive = $null
                }
                if ($null -ne $hive) {
                    return $hive
                }
            } else {
                Write-Status "Failed to load the offline hive $ntUserDat (reg.exe exit code $LASTEXITCODE)"
            }
        }
    }

    $users.Close()
    return $null
}

function Close-UserHive {
    param($Hive)

    if ($null -ne $Hive) {
        try { $Hive.Close() } catch { }
    }

    if ($OfflineHiveLoaded) {
        & reg.exe unload $OfflineHiveName 2>&1 | Out-Null
        if ($LASTEXITCODE -ne 0) {
            Write-Status "Failed to unload the offline hive $OfflineHiveName (reg.exe exit code $LASTEXITCODE)"
        }
        $script:OfflineHiveLoaded = $false
    }
}

function Get-RegistryStringValue {
    param($Hive, [string]$Path, [string]$Name)

    $key = $null
    try {
        $key = $Hive.OpenSubKey($Path, $false)
        if ($null -eq $key) {
            return $null
        }
        $value = $key.GetValue($Name, $null)
        if ($null -eq $value) {
            return $null
        }
        return [string]$value
    } catch {
        return $null
    } finally {
        if ($null -ne $key) { try { $key.Close() } catch { } }
    }
}

function Test-KeyExists {
    param($Hive, [string]$Path)

    $key = $null
    try {
        $key = $Hive.OpenSubKey($Path, $false)
        return ($null -ne $key)
    } catch {
        return $false
    } finally {
        if ($null -ne $key) { try { $key.Close() } catch { } }
    }
}

function Test-CommandKeyOwnedByLauncher {
    param($Hive, [string]$CommandKey)

    $command = Get-RegistryStringValue -Hive $Hive -Path $CommandKey -Name ''
    if ($null -eq $command) {
        return $false
    }

    $normalized = $command.Replace('/', '\').ToLowerInvariant()
    if ($normalized.Contains($LauncherFileName.ToLowerInvariant())) {
        return $true
    }
    if ($normalized.Contains($LegacyLauncherFileName.ToLowerInvariant())) {
        return $true
    }
    return $false
}

function Remove-KeyTree {
    param($Hive, [string]$Path)

    $separator = $Path.LastIndexOf('\')
    if ($separator -lt 0) {
        return $false
    }
    $parentPath = $Path.Substring(0, $separator)
    $name = $Path.Substring($separator + 1)

    $parent = $null
    try {
        $parent = $Hive.OpenSubKey($parentPath, $true)
        if ($null -eq $parent) {
            return $false
        }
        try {
            $parent.DeleteSubKeyTree($name, $false)
        } catch {
            # The key does not exist: nothing to remove.
            return $false
        }
        return $true
    } catch {
        Write-Status "Failed to remove '$Path': $($_.Exception.Message)"
        return $false
    } finally {
        if ($null -ne $parent) { try { $parent.Close() } catch { } }
    }
}

# ---------------------------------------------------------------------------
# Snapshot handling
# ---------------------------------------------------------------------------

function Read-RegistrySnapshot {
    param([string]$LocalAppData, [string]$RoamingAppData)

    $candidates = @()
    if ($LocalAppData -ne '') {
        $candidates += (Join-Path (Join-Path $LocalAppData $DataDirName) $SnapshotFileName)
        $candidates += (Join-Path (Join-Path $LocalAppData $LegacyDataDirName) $SnapshotFileName)
    }
    if ($RoamingAppData -ne '') {
        $candidates += (Join-Path (Join-Path $RoamingAppData 'com.sigma-file-manager.app') $LegacySnapshotFileName)
        $candidates += (Join-Path (Join-Path $RoamingAppData 'com.fluxfile.app') $LegacySnapshotFileName)
    }

    foreach ($candidate in $candidates) {
        if (-not (Test-Path $candidate)) {
            continue
        }
        try {
            $raw = Get-Content -Path $candidate -Raw -Encoding UTF8
            $snapshot = $raw | ConvertFrom-Json
            if ($null -eq $snapshot) {
                continue
            }
            if ([int]$snapshot.version -ne $SnapshotVersion) {
                Write-Status "Ignoring snapshot ${candidate}: unsupported version $($snapshot.version)"
                continue
            }
            $originalKeys = @($snapshot.original_keys)
            if ($originalKeys.Count -ne $RegistryRoots.Count) {
                Write-Status "Ignoring snapshot ${candidate}: expected $($RegistryRoots.Count) original roots, found $($originalKeys.Count)"
                continue
            }
            $matched = $true
            for ($i = 0; $i -lt $RegistryRoots.Count; $i++) {
                if ([string]$originalKeys[$i].path -ne $RegistryRoots[$i]) {
                    $matched = $false
                    break
                }
            }
            if (-not $matched) {
                Write-Status "Ignoring snapshot ${candidate}: the original roots do not match the expected paths"
                continue
            }
            Write-Status "Using registry snapshot $candidate"
            return $snapshot
        } catch {
            Write-Status "Failed to read the registry snapshot $candidate : $($_.Exception.Message)"
        }
    }

    return $null
}

function Convert-SnapshotValue {
    param($ValueSnapshot)

    $bytes = @()
    if ($null -ne $ValueSnapshot.bytes) {
        $bytes = [byte[]]@($ValueSnapshot.bytes)
    }
    $type = [string]$ValueSnapshot.value_type

    switch ($type) {
        'REG_SZ' {
            return @{ Kind = [Microsoft.Win32.RegistryValueKind]::String; Value = (ConvertFrom-Utf16Bytes -Bytes $bytes) }
        }
        'REG_EXPAND_SZ' {
            return @{ Kind = [Microsoft.Win32.RegistryValueKind]::ExpandString; Value = (ConvertFrom-Utf16Bytes -Bytes $bytes) }
        }
        'REG_MULTI_SZ' {
            $text = ConvertFrom-Utf16Bytes -Bytes $bytes
            $items = @()
            foreach ($part in ($text -split "`0")) {
                if ($part -ne '') { $items += $part }
            }
            return @{ Kind = [Microsoft.Win32.RegistryValueKind]::MultiString; Value = $items }
        }
        'REG_BINARY' {
            return @{ Kind = [Microsoft.Win32.RegistryValueKind]::Binary; Value = $bytes }
        }
        'REG_DWORD' {
            if ($bytes.Length -lt 4) { return $null }
            return @{ Kind = [Microsoft.Win32.RegistryValueKind]::DWord; Value = [System.BitConverter]::ToUInt32($bytes, 0) }
        }
        'REG_QWORD' {
            if ($bytes.Length -lt 8) { return $null }
            return @{ Kind = [Microsoft.Win32.RegistryValueKind]::QWord; Value = [System.BitConverter]::ToInt64($bytes, 0) }
        }
        default {
            Write-Status "Skipping the unsupported registry value type $type"
            return $null
        }
    }
}

function ConvertFrom-Utf16Bytes {
    param([byte[]]$Bytes)

    if ($null -eq $Bytes -or $Bytes.Length -eq 0) {
        return ''
    }
    $text = [System.Text.Encoding]::Unicode.GetString($Bytes)
    return $text.TrimEnd([char]0)
}

function Restore-KeySnapshot {
    param($Hive, $KeySnapshot)

    $path = [string]$KeySnapshot.path
    $separator = $path.LastIndexOf('\')
    if ($separator -lt 0) {
        return $false
    }
    $parentPath = $path.Substring(0, $separator)
    $name = $path.Substring($separator + 1)

    $parent = $null
    $key = $null
    try {
        $parent = $Hive.OpenSubKey($parentPath, $true)
        if ($null -eq $parent) {
            Write-Status "Failed to create the registry key '$parentPath'"
            return $false
        }
        # CreateSubKey, not OpenSubKey: Remove-KeyTree has just deleted this
        # key, so opening it can only ever fail and the recorded pre-takeover
        # state would never come back.
        $key = $parent.CreateSubKey($name)
        if ($null -eq $key) {
            Write-Status "Failed to create the registry key '$path'"
            return $false
        }

        $values = @()
        if ($null -ne $KeySnapshot.values) {
            $values = @($KeySnapshot.values)
        }
        foreach ($valueSnapshot in $values) {
            $converted = Convert-SnapshotValue -ValueSnapshot $valueSnapshot
            if ($null -eq $converted) {
                continue
            }
            $key.SetValue([string]$valueSnapshot.name, $converted.Value, $converted.Kind)
        }

        $subkeys = @()
        if ($null -ne $KeySnapshot.subkeys) {
            $subkeys = @($KeySnapshot.subkeys)
        }
        foreach ($subkey in $subkeys) {
            if ([bool]$subkey.existed) {
                Restore-KeySnapshot -Hive $Hive -KeySnapshot $subkey | Out-Null
            }
        }

        return $true
    } catch {
        Write-Status "Failed to restore the registry key '$path': $($_.Exception.Message)"
        return $false
    } finally {
        if ($null -ne $key) { try { $key.Close() } catch { } }
        if ($null -ne $parent) { try { $parent.Close() } catch { } }
    }
}

function Restore-RegistryRoot {
    param($Hive, $Snapshot, [string]$RootPath, [string]$CommandKeyPath)

    $original = $null
    if ($null -ne $Snapshot) {
        foreach ($key in @($Snapshot.original_keys)) {
            if ([string]$key.path -eq $RootPath) {
                $original = $key
                break
            }
        }
    }

    $existed = ($null -ne $original) -and [bool]$original.existed

    # Always drop whatever FluxFile wrote first, then recreate the recorded
    # pre-takeover state when there was one.
    $removed = Remove-KeyTree -Hive $Hive -Path $RootPath
    Write-Status "Root '$RootPath': snapshot existed=$existed; Remove-KeyTree=$removed"

    if ($existed) {
        return Restore-KeySnapshot -Hive $Hive -KeySnapshot $original
    }

    # The root is gone. A command key that outlives it is a leftover shell
    # that keeps shadowing the native HKLM handler, so drop it as well.
    if ($CommandKeyPath -ne '' -and (Test-KeyExists -Hive $Hive -Path $CommandKeyPath)) {
        if (Remove-KeyTree -Hive $Hive -Path $CommandKeyPath) {
            Write-Status "Removed the leftover command key '$CommandKeyPath'"
        } else {
            Write-Status "FAILED to remove the leftover command key '$CommandKeyPath'"
            return $false
        }
    }

    return $true
}

# ---------------------------------------------------------------------------
# Launcher deployment cleanup
# ---------------------------------------------------------------------------

function Remove-LauncherDeployment {
    param([string]$LocalAppData)

    if ($LocalAppData -eq '') {
        return
    }

    foreach ($directoryName in @($DataDirName, $LegacyDataDirName)) {
        $directory = Join-Path $LocalAppData $directoryName
        if (-not (Test-Path $directory)) {
            continue
        }
        foreach ($fileName in @($LauncherFileName, $LegacyLauncherFileName, $LaunchTargetFileName, $SnapshotFileName)) {
            $file = Join-Path $directory $fileName
            if (Test-Path $file) {
                try {
                    Remove-Item -Path $file -Force -ErrorAction Stop
                    $script:RemovedLauncherPaths += $file
                } catch {
                    Write-Status "Failed to remove '$file': $($_.Exception.Message)"
                }
            }
        }
        try {
            if ((Get-ChildItem -Path $directory -Force -ErrorAction Stop).Count -eq 0) {
                Remove-Item -Path $directory -Force -ErrorAction Stop
                $script:RemovedLauncherPaths += $directory
            }
        } catch {
            # A non-empty directory is fine: it may hold files owned by the user.
        }
    }
}

function Remove-LeftoverCommandKeys {
    param($Hive)

    # Windows rebuilds an empty shell command key when it re-registers the
    # folder handlers, so a leftover command key is not by itself proof that
    # the removal failed. Sweep the leftovers anyway: an empty command, or a
    # command that still points at the FluxFile launcher, must not survive.
    foreach ($commandKey in $CommandKeys) {
        if (-not (Test-KeyExists -Hive $Hive -Path $commandKey)) {
            continue
        }

        $value = Get-RegistryStringValue -Hive $Hive -Path $commandKey -Name ''
        $normalized = ''
        if ($null -ne $value) {
            $normalized = $value.Replace('/', '\').ToLowerInvariant()
        }
        $isEmpty = ($null -eq $value) -or ($value.Trim() -eq '')
        $isLauncher = $normalized.Contains($LauncherFileName.ToLowerInvariant()) -or
            $normalized.Contains($LegacyLauncherFileName.ToLowerInvariant())

        if (-not ($isEmpty -or $isLauncher)) {
            Write-Status "Leaving the command key '$commandKey' untouched: it points at another handler"
            continue
        }

        if (Remove-KeyTree -Hive $Hive -Path $commandKey) {
            Write-Status "Removed the leftover command key '$commandKey'"
            $script:RemovedCommandKeys += $commandKey
        } else {
            Write-Status "FAILED to remove the leftover command key '$commandKey'"
        }
    }
}

function Notify-ShellAboutAssociationChange {
    try {
        if (-not ('FluxFileShellNotify' -as [type])) {
            Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class FluxFileShellNotify
{
    [DllImport("shell32.dll", CharSet = CharSet.Auto, SetLastError = false)]
    public static extern void SHChangeNotify(int eventId, uint flags, IntPtr item1, IntPtr item2);
}
'@ -ErrorAction Stop
        }
        # SHCNE_ASSOCCHANGED = 0x08000000, SHCNF_IDLIST = 0x0000
        [FluxFileShellNotify]::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)
    } catch {
        Write-Status "Could not notify the shell about the association change: $($_.Exception.Message)"
    }
}

# ---------------------------------------------------------------------------
# Main
# ---------------------------------------------------------------------------

$OfflineHiveName = 'FluxFileRestoreOffline'

$resolved = Resolve-InteractiveUser
if ($null -eq $resolved) {
    Write-Status 'Could not resolve the interactive user; falling back to the current user hive.'
    $UserSid = [string](Get-CurrentUserSid)
    $UserProfile = [string]$env:USERPROFILE
} else {
    $UserSid = [string]$resolved.Sid
    $UserProfile = [string]$resolved.Profile
    Write-Status "Resolved the interactive user $UserSid via $($resolved.Method)"
}

$hive = $null
if ($UserSid -ne '') {
    $hive = Open-UserHive -Sid $UserSid -Profile $UserProfile
}
if ($null -eq $hive) {
    Write-Status 'Falling back to the current user hive (HKEY_CURRENT_USER).'
    $hive = [Microsoft.Win32.Registry]::CurrentUser
    if ($UserSid -eq '') {
        $UserSid = [string](Get-CurrentUserSid)
    }
}

$localAppData = ''
$roamingAppData = ''
if ($UserProfile -ne '') {
    $localAppData = Join-Path $UserProfile 'AppData\Local'
    $roamingAppData = Join-Path $UserProfile 'AppData\Roaming'
} else {
    $localAppData = [string]$env:LOCALAPPDATA
    $roamingAppData = [string]$env:APPDATA
}

try {
    $snapshot = Read-RegistrySnapshot -LocalAppData $localAppData -RoamingAppData $roamingAppData

    $ownedCount = 0
    for ($i = 0; $i -lt $RegistryRoots.Count; $i++) {
        $commandKey = $CommandKeys[$i]
        if (-not (Test-CommandKeyOwnedByLauncher -Hive $hive -CommandKey $commandKey)) {
            Write-Status "Leaving '$($RegistryRoots[$i])' untouched: it is not owned by FluxFile"
            continue
        }

        $ownedCount++
        if (Restore-RegistryRoot -Hive $hive -Snapshot $snapshot -RootPath $RegistryRoots[$i] -CommandKeyPath $CommandKeys[$i]) {
            $script:RestoredRoots += $RegistryRoots[$i]
            Write-Status "Restored '$($RegistryRoots[$i])'"
        } else {
            Write-Status "FAILED to restore '$($RegistryRoots[$i])'"
            $Status = 'error'
        }
    }

    if ($ownedCount -eq 0) {
        $Status = 'not-owned'
        Write-Status 'FluxFile does not own the default file manager role; nothing to restore.'
    } elseif ($Status -ne 'error') {
        $Status = 'restored'
    }

    Remove-LauncherDeployment -LocalAppData $localAppData

    if ($ownedCount -gt 0) {
        Notify-ShellAboutAssociationChange
        # The shell notification is what makes Windows rebuild its own empty
        # handler keys, so the sweep has to run after it.
        Remove-LeftoverCommandKeys -Hive $hive
    }
} catch {
    Write-Status "Unexpected error: $($_.Exception.Message)"
    $Status = 'error'
} finally {
    Close-UserHive -Hive $hive
}

Write-Status "STATUS=$Status"
Write-SummaryLine -Key 'STATUS' -Value $Status
Write-SummaryLine -Key 'USER_SID' -Value $UserSid
Write-SummaryLine -Key 'RESTORED_ROOTS' -Value ($RestoredRoots -join ';')
Write-SummaryLine -Key 'REMOVED_LAUNCHER_FILES' -Value ($RemovedLauncherPaths -join ';')
Write-SummaryLine -Key 'REMOVED_COMMAND_KEYS' -Value ($RemovedCommandKeys -join ';')

if ($Status -eq 'error') {
    exit 1
}
exit 0
