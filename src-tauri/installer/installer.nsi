; ============================================================================
; AFM PATCH - vendored copy of the Tauri NSIS installer template.
;
; This file is the Tauri v2.12.0 NSIS installer template, copied from
;   crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi
;   (tag tauri-v2.12.0)
; and patched with exactly ONE insertion, marked "AFM PATCH (2026-10-29)".
;
; Why vendor it at all: the upgrade path calls the OLD uninstaller, and the
; old uninstaller is an already published binary that cannot be changed. The
; only place where the application can still be closed before that call is
; this template, so the fix has to live here.
;
; MAINTENANCE: @tauri-apps/cli is pinned to 2.12.0 for exactly this reason.
; Bumping the CLI means re-vendoring this file from the matching tauri tag
; and re-applying the patch. The guard in
; src-tauri/installer/__tests__/nsis-template-patch.test.ts checks that the
; patch is present and that it sits BEFORE the call of the old uninstaller.
; ============================================================================
Unicode true
ManifestDPIAware true
; Add in `dpiAwareness` `PerMonitorV2` to manifest for Windows 10 1607+ (note this should not affect lower versions since they should be able to ignore this and pick up `dpiAware` `true` set by `ManifestDPIAware true`)
; Currently undocumented on NSIS's website but is in the Docs folder of source tree, see
; https://github.com/kichik/nsis/blob/5fc0b87b819a9eec006df4967d08e522ddd651c9/Docs/src/attributes.but#L286-L300
; https://github.com/tauri-apps/tauri/pull/10106
ManifestDPIAwareness PerMonitorV2

!if "{{compression}}" == "none"
  SetCompress off
!else
  ; Set the compression algorithm. We default to LZMA.
  SetCompressor /SOLID "{{compression}}"
!endif

; Keep above !include to stay ahead of any plugin command
; see https://github.com/tauri-apps/tauri/pull/15422#discussion_r3289239624
{{#if signed_plugins_path}}
!addplugindir "{{signed_plugins_path}}"
{{/if}}

!include MUI2.nsh
!include FileFunc.nsh
!include x64.nsh
!include WordFunc.nsh
!include "utils.nsh"
!include "FileAssociation.nsh"
!include "Win\COM.nsh"
!include "Win\Propkey.nsh"
!include "Win\RestartManager.nsh"
!include "StrFunc.nsh"
${StrCase}
${StrLoc}

{{#if installer_hooks}}
!include "{{installer_hooks}}"
{{/if}}

!define WEBVIEW2APPGUID "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

!define MANUFACTURER "{{manufacturer}}"
!define PRODUCTNAME "{{product_name}}"
!define VERSION "{{version}}"
!define VERSIONWITHBUILD "{{version_with_build}}"
!define HOMEPAGE "{{homepage}}"
!define INSTALLMODE "{{install_mode}}"
!define LICENSE "{{license}}"
!define INSTALLERICON "{{installer_icon}}"
!define SIDEBARIMAGE "{{sidebar_image}}"
!define HEADERIMAGE "{{header_image}}"
!define UNINSTALLERICON "{{uninstaller_icon}}"
!define UNINSTALLERHEADERIMAGE "{{uninstaller_header_image}}"
!define MAINBINARYNAME "{{main_binary_name}}"
!define MAINBINARYSRCPATH "{{main_binary_path}}"
!define BUNDLEID "{{bundle_id}}"
!define COPYRIGHT "{{copyright}}"
!define OUTFILE "{{out_file}}"
!define ARCH "{{arch}}"
!define ADDITIONALPLUGINSPATH "{{additional_plugins_path}}"
!define ALLOWDOWNGRADES "{{allow_downgrades}}"
!define DISPLAYLANGUAGESELECTOR "{{display_language_selector}}"
!define INSTALLWEBVIEW2MODE "{{install_webview2_mode}}"
!define WEBVIEW2INSTALLERARGS "{{webview2_installer_args}}"
!define WEBVIEW2BOOTSTRAPPERPATH "{{webview2_bootstrapper_path}}"
!define WEBVIEW2INSTALLERPATH "{{webview2_installer_path}}"
!define MINIMUMWEBVIEW2VERSION "{{minimum_webview2_version}}"
!define UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCTNAME}"
!define MANUKEY "Software\${MANUFACTURER}"
!define MANUPRODUCTKEY "${MANUKEY}\${PRODUCTNAME}"
!define UNINSTALLERSIGNCOMMAND "{{uninstaller_sign_cmd}}"
!define ESTIMATEDSIZE "{{estimated_size}}"
!define STARTMENUFOLDER "{{start_menu_folder}}"

; ---------------------------------------------------------------------------
; Legacy brand constants -- READ ONLY. These values describe what is ALREADY
; installed on user machines, so they are facts, not configuration:
;   - uninstall key : Software\Microsoft\Windows\CurrentVersion\Uninstall\Alpha File Manager
;   - MANU key      : Software\kizemo\Alpha File Manager (HKLM and HKCU)
;   - app data dir  : com.sigma-file-manager.app
;   - main binary   : alpha-file-manager.exe
;
; installer.nsi is an UN-RENDERED handlebars template, so the previous brand's
; values cannot be derived from {{product_name}} -- they have to be spelled out
; here. The Rust side keeps the same values in src-tauri/src/legacy_paths.rs
; and both sides are pinned together by
; src-tauri/installer/__tests__/fluxfile-cross-brand.test.ts.
; ---------------------------------------------------------------------------
!define LEGACYPRODUCTNAME "Alpha File Manager"
!define LEGACYUNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Alpha File Manager"
!define LEGACYMANUPRODUCTKEY "Software\kizemo\Alpha File Manager"
!define LEGACYDATADIRNAME "com.sigma-file-manager.app"
!define LEGACYMAINBINARYNAME "alpha-file-manager.exe"
!define LEGACYBACKUPDIRNAME "FluxFileLegacyBackup"

; ---------------------------------------------------------------------------
; Preferred install location (product decision, 2026-12-09).
;
; The product ships with "D:\Program Files\FluxFile" as its default install
; directory and falls back to the C: drive when D: is not present on the
; machine. These are product decisions, NOT part of the frozen previous-brand
; constants above, so they live in their own block and never take part in the
; cross-brand upgrade contract.
; ---------------------------------------------------------------------------
!define PREFERREDINSTALLDRIVE "D:"
!define PREFERREDINSTALLROOT "D:\Program Files"

Var PassiveMode
Var UpdateMode
Var NoShortcutMode
Var WixMode
Var OldMainBinaryName
; Preferred-install helpers (2026-12-09). Same rule as the other Flux* vars:
; they only ever write into their own variable, never into $0-$9 / $R0-$R9.
Var FluxPreferredDriveType
Var FluxPreviousInstallLastSegment
Var FluxPreferredInstallDir

; Cross-brand upgrade state (previous brand = Alpha File Manager).
Var FluxLegacyInstalled
Var FluxLegacyUninstallString
Var FluxLegacyInstDir
Var FluxLegacyVersion
Var FluxLegacyUninstalling
; Cross-brand backup bookkeeping (see FluxBackupLegacyAppData).
Var FluxCountResult
Var FluxBackupCurSrc
Var FluxBackupCurDst
Var FluxBackupCurLabel
Var FluxBackupCurExit
Var FluxBackupCurSrcCount
Var FluxBackupCurDstCount
Var FluxBackupCurStatus
Var FluxBackupReport
; Register hygiene (2026-12-09): the helpers below must never write into
; the template registers ($0-$9, $R0-$R9). FileOpen / FileRead keep their
; handle in the variable they are given, so a helper that used $0 destroyed
; the ExecWait exit code and made "Unable to uninstall" fire on a
; successful uninstall. Every helper now owns its Flux* variables.
Var FluxLogLine
Var FluxCountSrc
Var FluxCountChar
Var FluxFileHandle

Name "${PRODUCTNAME}"
BrandingText "${COPYRIGHT}"
OutFile "${OUTFILE}"

; We don't actually use this value as default install path,
; it's just for nsis to append the product name folder in the directory selector
; https://nsis.sourceforge.io/Reference/InstallDir
!define PLACEHOLDER_INSTALL_DIR "placeholder\${PRODUCTNAME}"
InstallDir "${PLACEHOLDER_INSTALL_DIR}"

VIProductVersion "${VERSIONWITHBUILD}"
VIAddVersionKey "ProductName" "${PRODUCTNAME}"
VIAddVersionKey "FileDescription" "${PRODUCTNAME}"
VIAddVersionKey "LegalCopyright" "${COPYRIGHT}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"

# additional plugins
!addplugindir "${ADDITIONALPLUGINSPATH}"

; Uninstaller signing command
!if "${UNINSTALLERSIGNCOMMAND}" != ""
  !uninstfinalize '${UNINSTALLERSIGNCOMMAND}'
!endif

; Handle install mode, `perUser`, `perMachine` or `both`
!if "${INSTALLMODE}" == "perMachine"
  RequestExecutionLevel admin
!endif

!if "${INSTALLMODE}" == "currentUser"
  RequestExecutionLevel user
!endif

!if "${INSTALLMODE}" == "both"
  !define MULTIUSER_MUI
  !define MULTIUSER_INSTALLMODE_INSTDIR "${PRODUCTNAME}"
  !define MULTIUSER_INSTALLMODE_COMMANDLINE
  !if "${ARCH}" == "x64"
    !define MULTIUSER_USE_PROGRAMFILES64
  !else if "${ARCH}" == "arm64"
    !define MULTIUSER_USE_PROGRAMFILES64
  !endif
  !define MULTIUSER_INSTALLMODE_DEFAULT_REGISTRY_KEY "${UNINSTKEY}"
  !define MULTIUSER_INSTALLMODE_DEFAULT_REGISTRY_VALUENAME "CurrentUser"
  !define MULTIUSER_INSTALLMODEPAGE_SHOWUSERNAME
  !define MULTIUSER_INSTALLMODE_FUNCTION RestorePreviousInstallLocation
  !define MULTIUSER_EXECUTIONLEVEL Highest
  !include MultiUser.nsh
!endif

; Installer icon
!if "${INSTALLERICON}" != ""
  !define MUI_ICON "${INSTALLERICON}"
!endif

; Installer sidebar image
!if "${SIDEBARIMAGE}" != ""
  !define MUI_WELCOMEFINISHPAGE_BITMAP "${SIDEBARIMAGE}"
!endif

; Enable header images for installer and uninstaller pages when either image is configured.
!if "${HEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE
!else if "${UNINSTALLERHEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE
!endif

; Installer header image
!if "${HEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE_BITMAP "${HEADERIMAGE}"
!endif

; Uninstaller header image
!if "${UNINSTALLERHEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE_UNBITMAP "${UNINSTALLERHEADERIMAGE}"
!endif

; Uninstaller icon
!if "${UNINSTALLERICON}" != ""
  !define MUI_UNICON "${UNINSTALLERICON}"
!endif

; Define registry key to store installer language
!define MUI_LANGDLL_REGISTRY_ROOT "HKCU"
!define MUI_LANGDLL_REGISTRY_KEY "${MANUPRODUCTKEY}"
!define MUI_LANGDLL_REGISTRY_VALUENAME "Installer Language"

; Installer pages, must be ordered as they appear
; 1. Welcome Page
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
!insertmacro MUI_PAGE_WELCOME

; 2. License Page (if defined)
!if "${LICENSE}" != ""
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !insertmacro MUI_PAGE_LICENSE "${LICENSE}"
!endif

; 3. Install mode (if it is set to `both`)
!if "${INSTALLMODE}" == "both"
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !insertmacro MULTIUSER_PAGE_INSTALLMODE
!endif

; 4. Custom page to ask user if he wants to reinstall/uninstall
;    only if a previous installation was detected
Var ReinstallPageCheck
Page custom PageReinstall PageLeaveReinstall

; ---------------------------------------------------------------------------
; FluxDetectLegacyInstall -- look for an installation of the PREVIOUS brand.
;
; ${UNINSTKEY} and ${MANUPRODUCTKEY} are derived from ${PRODUCTNAME}, so after
; the rename they no longer point at the installation the previous version
; wrote. Without this detection the reinstall page was skipped and the previous
; installation was left behind: two products, two data folders, two entries in
; Add/Remove programs.
;
; The previous version was a per-machine install (HKLM); HKCU is checked too
; because the previous MANU key exists in both hives.
; ---------------------------------------------------------------------------
Function FluxDetectLegacyInstall
  StrCpy $FluxLegacyInstalled 0
  StrCpy $FluxLegacyUninstallString ""
  StrCpy $FluxLegacyInstDir ""
  StrCpy $FluxLegacyVersion ""
  StrCpy $FluxLegacyUninstalling 0

  ReadRegStr $R0 HKLM "${LEGACYUNINSTKEY}" "UninstallString"
  ReadRegStr $R1 HKCU "${LEGACYUNINSTKEY}" "UninstallString"

  ${If} "$R0$R1" != ""
    StrCpy $FluxLegacyInstalled 1

    ${If} $R0 != ""
      StrCpy $FluxLegacyUninstallString $R0
    ${Else}
      StrCpy $FluxLegacyUninstallString $R1
    ${EndIf}

    ReadRegStr $R0 HKLM "${LEGACYUNINSTKEY}" "DisplayVersion"
    ${If} $R0 == ""
      ReadRegStr $R0 HKCU "${LEGACYUNINSTKEY}" "DisplayVersion"
    ${EndIf}
    StrCpy $FluxLegacyVersion $R0

    ReadRegStr $R0 HKLM "${LEGACYMANUPRODUCTKEY}" ""
    ${If} $R0 == ""
      ReadRegStr $R0 HKCU "${LEGACYMANUPRODUCTKEY}" ""
    ${EndIf}
    StrCpy $FluxLegacyInstDir $R0
    StrCpy $FluxLogLine "legacy-detect installed=$FluxLegacyInstalled version='$FluxLegacyVersion' dir='$FluxLegacyInstDir'"
    Call FluxAppendUpgradeLog
  ${EndIf}
FunctionEnd

; ---------------------------------------------------------------------------
; FluxBackupLegacyAppData -- copy the previous brand's profile data into
; %TEMP%\FluxFileLegacyBackup BEFORE the previous uninstaller runs.
;
; The layout is a hard contract with the Rust side
; (src-tauri/src/data_migration.rs::backup_data_dirs):
;   %TEMP%\FluxFileLegacyBackup\Roaming  <- %APPDATA%\com.sigma-file-manager.app
;   %TEMP%\FluxFileLegacyBackup\Local    <- %LOCALAPPDATA%\com.sigma-file-manager.app
;
; Why it has to happen here: the migration runs at the first start of the new
; version, i.e. AFTER the previous uninstaller has been started, and that
; uninstaller owns %APPDATA%\com.sigma-file-manager.app -- it may clear it.
; robocopy /E is used because the profile has sub directories (user-data\,
; logs\, extensions\ ...) and NSIS CopyFiles does not recurse.
; ---------------------------------------------------------------------------
; ---------------------------------------------------------------------------
; FluxCountProfileFiles -- count the files of a profile directory, applying
; the same exclusions as the copy.
;
;   $1              : directory to count
;   $FluxCountResult : the number of files (as a string)
;
; The count runs through cmd.exe on purpose: robocopy's summary is localized
; and PowerShell's output depends on the console culture, while
; "find /v /c" prints the bare number of lines it read.
;
; Exclusions (identical to the copy and to the Rust side, data_migration.rs):
;   \EBWebView\    WebView2 profile -- rebuilt by the new brand
;   \icon-probes\  icon probe cache -- rebuilt by the new brand
;   *.log          runtime logs -- not user data
; ---------------------------------------------------------------------------
; ---------------------------------------------------------------------------
; FluxCountProfileFiles -- count the files of a profile directory, applying
; the same exclusions as the copy.
;
;   $1              : directory to count
;   $FluxCountResult : the number of files (as a string)
;
; The count runs through cmd.exe on purpose: robocopy's summary is localized
; and PowerShell's output depends on the console culture, while
; "find /v /c" prints the bare number of lines it read.
;
; Exclusions (identical to the copy and to the Rust side, data_migration.rs):
;   \EBWebView\    WebView2 profile -- rebuilt by the new brand
;   \icon-probes\  icon probe cache -- rebuilt by the new brand
;   *.log          runtime logs -- not user data
; ---------------------------------------------------------------------------
; ---------------------------------------------------------------------------
; FluxCountProfileFiles -- count the files of a profile directory, applying
; the same exclusions as the copy.
;
;   $1               : directory to count
;   $FluxCountResult : the number of files (as a string)
;
; The count runs through cmd.exe on purpose: robocopy's summary is localized
; and PowerShell's output depends on the console culture, while "find /c"
; prints the bare number of lines it read.
;
; The number is written to a file and read back with FileRead, because
; FileRead drops the line terminator while nsExec keeps it -- and a trailing
; CR would make the value unusable as an integer.
;
; NSIS QUOTING TRAP (this is what broke the first version of this backup):
; the command MUST be written in DOUBLE quotes. Inside single quotes NSIS does
; not expand runtime variables, so 'cmd /c dir "$1"' looks for a directory
; literally named "$1" and silently counts zero files. Inside a double quoted
; NSIS string a literal double quote has to be written as `"`.
;
; Exclusions (identical to the copy and to the Rust side, data_migration.rs):
;   \EBWebView\    WebView2 profile -- rebuilt by the new brand
;   \icon-probes\  icon probe cache -- rebuilt by the new brand
;   *.log          runtime logs -- not user data
; The log filter uses the character class [$] instead of a trailing "$",
; because a "$" right in front of a closing quote is read by NSIS as the
; start of a variable name and is silently dropped. [$] is findstr's way of
; matching a literal dollar sign, and it anchors the mask at the end of the
; file name -- exactly like robocopy's /XF *.log.
; ---------------------------------------------------------------------------
; ---------------------------------------------------------------------------
; FluxCountProfileFiles -- count the files of a profile directory, applying
; the same exclusions as the copy.
;
;   $1               : directory to count
;   $FluxCountResult : the number of files (as a string)
;
; The count runs through cmd.exe on purpose: robocopy's summary is localized
; and PowerShell's output depends on the console culture, while "find /c"
; prints the bare number of lines it read.
;
; The number is written to a file and read back with FileRead, because
; FileRead drops the line terminator while nsExec keeps it -- and a trailing
; CR would make the value unusable as an integer.
;
; NSIS QUOTING RULES (measured on this machine on 2026-12-09, after the first
; real-machine attempt failed):
;   * Every command line below is written as a SINGLE quoted NSIS string and
;     uses plain double quotes around the paths. NSIS still expands $TEMP /
;     $1 inside single quotes, and the plain double quotes reach the child
;     process as real quotes. Measured:
;       StrCpy $0 'robocopy "$TEMP\a" "$TEMP\b" /E'
;       => robocopy "C:\Users\...\Temp\a" "C:\Users\...\Temp\b" /E
;   * A double quoted NSIS string with a backtick escaped double quote
;     ("... `"path`" ...") does NOT work: the backtick is a string delimiter
;     in NSIS, so the command line arrives malformed (robocopy exit 16,
;     "no destination directory specified"). Do not use it.
;   * The first version of this backup wrote the command in double quotes
;     with backticks; that is exactly why it copied nothing.
;   * A cmd style %TEMP% is never expanded by NSIS, so only $TEMP is used.
;   * A "$" is never allowed right in front of a closing quote: NSIS reads it
;     as the start of a variable name and drops it silently (that is why the
;     log filter below uses a plain substring match and no "$" anchor).
;
; Exclusions (identical to the copy and to the Rust side, data_migration.rs):
;   \EBWebView\    WebView2 profile -- rebuilt by the new brand
;   \icon-probes\  icon probe cache -- rebuilt by the new brand
;   .log           runtime logs -- not user data
; The copy excludes them with the masks *.log* (file) and *.log* (dir), so
; the filter has to match "any path that contains .log" as well.
; ---------------------------------------------------------------------------
; ---------------------------------------------------------------------------
; FluxCountProfileFiles -- count the files of a profile directory, applying
; the same exclusions as the copy.
;
;   $1               : directory to count
;   $FluxCountResult : the number of files (as a string)
;
; The count runs through cmd.exe on purpose: robocopy's summary is localized
; and PowerShell's output depends on the console culture, while "find /c"
; prints the bare number of lines it read.
;
; The number is written to a file and read back with FileRead. FileRead keeps
; the line terminator (a bare CR on this build), so the value is trimmed of
; CR / LF before it is used -- otherwise the trailing CR would break every
; line of the report it is written into.
;
; NSIS QUOTING RULES (measured on this machine on 2026-12-09, after the first
; real-machine attempt failed):
;   * Every command line below is written as a SINGLE quoted NSIS string and
;     uses plain double quotes around the paths. NSIS still expands $TEMP /
;     $1 inside single quotes, and the plain double quotes reach the child
;     process as real quotes. Measured:
;       StrCpy $0 'robocopy "$TEMP\a" "$TEMP\b" /E'
;       => robocopy "C:\Users\...\Temp\a" "C:\Users\...\Temp\b" /E
;   * A double quoted NSIS string with a backtick escaped double quote
;     ("... `"path`" ...") does NOT work: the backtick is a string delimiter
;     in NSIS, so the command line arrives malformed (robocopy exit 16,
;     "no destination directory specified"). Do not use it.
;   * The first version of this backup wrote the command in double quotes
;     with backticks; that is exactly why it copied nothing.
;   * A cmd style %TEMP% is never expanded by NSIS, so only $TEMP is used.
;   * A "$" is never allowed right in front of a closing quote: NSIS reads it
;     as the start of a variable name and drops it silently (that is why the
;     log filter below uses a plain substring match and no "$" anchor).
;
; Exclusions (identical to the copy and to the Rust side, data_migration.rs):
;   \EBWebView\    WebView2 profile -- rebuilt by the new brand
;   \icon-probes\  icon probe cache -- rebuilt by the new brand
;   .log           runtime logs -- not user data
; The copy excludes them with the masks *.log* (file) and *.log* (dir), so
; the filter has to match "any path that contains .log" as well.
; ---------------------------------------------------------------------------
Function FluxCountProfileFiles
  StrCpy $FluxCountResult 0
  ClearErrors
  Delete "$TEMP\fluxfile-filecount.txt"
  ClearErrors
  nsExec::ExecToLog 'cmd /c dir /s /b /a-d "$FluxCountSrc" 2>nul | findstr /v /i /c:\EBWebView\ /c:\icon-probes\ | findstr /v /i /c:.log | find /c ":" > "$TEMP\fluxfile-filecount.txt"'
  ClearErrors
  FileOpen $FluxFileHandle "$TEMP\fluxfile-filecount.txt" r
  ${If} $FluxFileHandle == ""
    ClearErrors
  ${Else}
    FileRead $FluxFileHandle $FluxCountResult
    FileClose $FluxFileHandle
    ClearErrors
  ${EndIf}

  ; FileRead KEEPS the line terminator (measured on this machine: a bare CR
  ; stayed behind, so every "src_files=<n> dst_files=<n>" pair of the report
  ; was broken in two lines). Trim CR / LF by hand instead of pulling in
  ; StrFunc.nsh: this block is compiled both by installer.nsi and by the
  ; standalone probe, so it has to stay self contained.
  ${If} $FluxCountResult == ""
    StrCpy $FluxCountResult 0
    Goto flux_count_done
  ${EndIf}
  flux_count_trim:
  StrCpy $FluxCountChar $FluxCountResult 1 -1
  ${If} $FluxCountChar == "$\r"
  ${OrIf} $FluxCountChar == "$\n"
    StrCpy $FluxCountResult $FluxCountResult -1
    ${If} $FluxCountResult == ""
      StrCpy $FluxCountResult 0
      Goto flux_count_done
    ${EndIf}
    Goto flux_count_trim
  ${EndIf}
  flux_count_done:
FunctionEnd

; ---------------------------------------------------------------------------
; FluxBackupCopyOne -- copy one profile directory and PROVE that it happened.
;
;   in : $FluxBackupCurSrc / $FluxBackupCurDst / $FluxBackupCurLabel
;   out: $FluxBackupCurExit / $FluxBackupCurSrcCount / $FluxBackupCurDstCount /
;        $FluxBackupCurStatus
;
; The status is derived from the file counts, not from robocopy's exit code
; alone: robocopy reports success (exit 0 / 1) even when it copied nothing at
; all, which is exactly how the previous version of this function ended up
; claiming a backup it never made.
;
; The counts have to be EQUAL, not merely "the target has at least as many
; files": the target is emptied before the copy (see FluxBackupLegacyAppData),
; so equality means "every file of the source is in the target".
;
; IfFileExists (not ${FileExists}) is used on purpose: the wildcard form
; "dir\*" is the only one that tells "the directory exists and has content"
; apart from "the directory exists but is empty".
; ---------------------------------------------------------------------------
Function FluxBackupCopyOne
  StrCpy $FluxBackupCurExit 0
  StrCpy $FluxBackupCurSrcCount 0
  StrCpy $FluxBackupCurDstCount 0
  StrCpy $FluxBackupCurStatus "no-source"

  IfFileExists "$FluxBackupCurSrc\*" 0 flux_backup_no_source
  DetailPrint "==> [FLUX-BACKUP] $FluxBackupCurLabel: copying $FluxBackupCurSrc -> $FluxBackupCurDst"
  ClearErrors
  nsExec::ExecToLog 'robocopy "$FluxBackupCurSrc" "$FluxBackupCurDst" /E /XJ /NFL /NDL /NJH /NJS /NP /R:1 /W:1 /XD EBWebView icon-probes *.log* /XF *.log*'
  Pop $FluxBackupCurExit
  ClearErrors

  StrCpy $FluxCountSrc "$FluxBackupCurSrc"
  Call FluxCountProfileFiles
  StrCpy $FluxBackupCurSrcCount $FluxCountResult

  StrCpy $FluxCountSrc "$FluxBackupCurDst"
  Call FluxCountProfileFiles
  StrCpy $FluxBackupCurDstCount $FluxCountResult

  ClearErrors
  ${If} $FluxBackupCurExit >= 8
    StrCpy $FluxBackupCurStatus "robocopy-failed"
  ${ElseIf} $FluxBackupCurSrcCount == 0
    StrCpy $FluxBackupCurStatus "no-files"
  ${ElseIf} $FluxBackupCurDstCount == $FluxBackupCurSrcCount
    StrCpy $FluxBackupCurStatus "complete"
  ${Else}
    StrCpy $FluxBackupCurStatus "incomplete"
  ${EndIf}

  DetailPrint "==> [FLUX-BACKUP] $FluxBackupCurLabel: status=$FluxBackupCurStatus src_files=$FluxBackupCurSrcCount dst_files=$FluxBackupCurDstCount robocopy_exit=$FluxBackupCurExit"
  Goto flux_backup_copy_done
  flux_backup_no_source:
  DetailPrint "==> [FLUX-BACKUP] $FluxBackupCurLabel: no source directory ($FluxBackupCurSrc)"
  flux_backup_copy_done:
FunctionEnd

; ---------------------------------------------------------------------------
; FluxBackupLegacyAppData -- copy the previous brand's profile data into
; %TEMP%\FluxFileLegacyBackup BEFORE the previous uninstaller runs.
; The layout is a hard contract with the Rust side
; (src-tauri/src/data_migration.rs::backup_data_dirs):
;   %TEMP%\FluxFileLegacyBackup\Roaming  <- %APPDATA%\com.sigma-file-manager.app
;   %TEMP%\FluxFileLegacyBackup\Local    <- %LOCALAPPDATA%\com.sigma-file-manager.app
;
; Changes of 2026-12-09 (after the first real-machine attempt):
;   1. The source directory is located explicitly, with $PROFILE as the
;      fallback: a per-machine installer runs elevated, so NSIS's $APPDATA
;      can point at a different profile than the one the previous brand
;      wrote to.
;   2. Every shell command is a single quoted NSIS string with plain double
;      quotes around the paths (see the quoting note above
;      FluxCountProfileFiles). The first version used double quotes with
;      backtick escapes and NSIS never expanded $APPDATA / $1 -- robocopy
;      received the literal text `$APPDATA\com.sigma-file-manager.app`,
;      copied nothing, and the installer still claimed a successful backup.
;   3. The copy excludes the same entries the Rust side excludes
;      (EBWebView, icon-probes, *.log) -- they are rebuilt by the new brand
;      and they are by far the biggest part of the profile (~490 MB).
;   4. The target is emptied first, so the file count comparison is a real
;      proof and not a comparison against leftovers of an earlier attempt.
;      Nothing is lost: this runs before the previous uninstaller, so the
;      source still holds the complete profile (including the focus-sync
;      extension that the old uninstaller deletes afterwards).
;   5. The result is VERIFIED by comparing the number of files in the source
;      and in the target, and the real numbers are written to
;      %TEMP%\FluxFileLegacyBackup\backup-report.txt and to
;      %TEMP%\fluxfile-upgrade.log. DetailPrint alone leaves no trace.
;   6. A failed backup NEVER aborts the upgrade: the previous uninstaller is
;      always started with /UPDATE, so it does not delete the profile, and
;      the Rust side migrates the profile on the first start of the new
;      brand.
; ---------------------------------------------------------------------------
Function FluxBackupLegacyAppData
  DetailPrint "==> [FLUX-BACKUP] Backing up the previous profile data ..."
  ClearErrors
  CreateDirectory "$TEMP\${LEGACYBACKUPDIRNAME}"
  ClearErrors
  RMDir /r "$TEMP\${LEGACYBACKUPDIRNAME}\Roaming"
  ClearErrors
  RMDir /r "$TEMP\${LEGACYBACKUPDIRNAME}\Local"
  ClearErrors
  CreateDirectory "$TEMP\${LEGACYBACKUPDIRNAME}\Roaming"
  ClearErrors
  CreateDirectory "$TEMP\${LEGACYBACKUPDIRNAME}\Local"
  ClearErrors

  StrCpy $FluxBackupReport ""

  ; --- roaming -----------------------------------------------------------
  StrCpy $FluxBackupCurSrc "$PROFILE\AppData\Roaming\${LEGACYDATADIRNAME}"
  IfFileExists "$FluxBackupCurSrc\*" 0 flux_backup_roaming_fallback
  Goto flux_backup_roaming_ready
  flux_backup_roaming_fallback:
  StrCpy $FluxBackupCurSrc "$APPDATA\${LEGACYDATADIRNAME}"
  flux_backup_roaming_ready:
  StrCpy $FluxBackupCurDst "$TEMP\${LEGACYBACKUPDIRNAME}\Roaming"
  StrCpy $FluxBackupCurLabel "roaming"
  Call FluxBackupCopyOne
  StrCpy $FluxBackupReport "$FluxBackupReport$FluxBackupCurLabel src=$FluxBackupCurSrc dst=$FluxBackupCurDst src_files=$FluxBackupCurSrcCount dst_files=$FluxBackupCurDstCount robocopy_exit=$FluxBackupCurExit status=$FluxBackupCurStatus$\r$\n"

  ; --- local -------------------------------------------------------------
  StrCpy $FluxBackupCurSrc "$PROFILE\AppData\Local\${LEGACYDATADIRNAME}"
  IfFileExists "$FluxBackupCurSrc\*" 0 flux_backup_local_fallback
  Goto flux_backup_local_ready
  flux_backup_local_fallback:
  StrCpy $FluxBackupCurSrc "$LOCALAPPDATA\${LEGACYDATADIRNAME}"
  flux_backup_local_ready:
  StrCpy $FluxBackupCurDst "$TEMP\${LEGACYBACKUPDIRNAME}\Local"
  StrCpy $FluxBackupCurLabel "local"
  Call FluxBackupCopyOne
  StrCpy $FluxBackupReport "$FluxBackupReport$FluxBackupCurLabel src=$FluxBackupCurSrc dst=$FluxBackupCurDst src_files=$FluxBackupCurSrcCount dst_files=$FluxBackupCurDstCount robocopy_exit=$FluxBackupCurExit status=$FluxBackupCurStatus$\r$\n"

  Call FluxBackupWriteReport
FunctionEnd

; ---------------------------------------------------------------------------
; FluxBackupWriteReport -- durable proof of the backup.
;
;   %TEMP%\FluxFileLegacyBackup\backup-report.txt  (one line per profile)
;   %TEMP%\fluxfile-upgrade.log                    (the same lines, appended)
;
; The install log (%TEMP%\alpha-file-manager-install.log) only holds what
; write-install-log.ps1 writes, and that script is not on disk yet while the
; reinstall page runs -- so the backup needs a trace of its own. Without one,
; "the profile data was backed up" is an unfalsifiable claim (and on the
; real machine it was false).
; ---------------------------------------------------------------------------
Function FluxBackupWriteReport
  ClearErrors
  FileOpen $FluxFileHandle "$TEMP\${LEGACYBACKUPDIRNAME}\backup-report.txt" w
  ${If} $FluxFileHandle == ""
    ClearErrors
    DetailPrint "==> WARNING: [FLUX-BACKUP] could not write backup-report.txt"
  ${Else}
    FileWrite $FluxFileHandle "backup of the previous brand's profile data$\r$\n"
    FileWrite $FluxFileHandle "excluded: EBWebView, icon-probes, *.log$\r$\n"
    FileWrite $FluxFileHandle "$FluxBackupReport"
    FileClose $FluxFileHandle
    ClearErrors
  ${EndIf}

  StrCpy $FluxLogLine "[FLUX-BACKUP] $FluxBackupReport"
  Call FluxAppendUpgradeLog
FunctionEnd

; ---------------------------------------------------------------------------
; FluxAppendUpgradeLog -- append one line to %TEMP%\fluxfile-upgrade.log.
;
;   $1 : the line
;
; The upgrade chain (legacy detection -> backup -> uninstall -> registry
; cleanup) has to be reconstructable after the fact. DetailPrint goes to the
; installer's own log window and is not persisted anywhere else.
; ---------------------------------------------------------------------------
Function FluxAppendUpgradeLog
  ClearErrors
  FileOpen $FluxFileHandle "$TEMP\fluxfile-upgrade.log" a
  ${If} $FluxFileHandle == ""
    ClearErrors
    Return
  ${EndIf}
  FileWrite $FluxFileHandle "$FluxLogLine$\r$\n"
  FileClose $FluxFileHandle
  ClearErrors
FunctionEnd






Function PageReinstall
  ; A previous-brand installation counts as an existing installation: the
  ; upgrade has to uninstall it instead of installing a second product.
  Call FluxDetectLegacyInstall
  ; Uninstall previous WiX installation if exists.
  ;
  ; A WiX installer stores the installation info in registry
  ; using a UUID and so we have to loop through all keys under
  ; `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall`
  ; and check if `DisplayName` and `Publisher` keys match ${PRODUCTNAME} and ${MANUFACTURER}
  ;
  ; This has a potential issue that there maybe another installation that matches
  ; our ${PRODUCTNAME} and ${MANUFACTURER} but wasn't installed by our WiX installer,
  ; however, this should be fine since the user will have to confirm the uninstallation
  ; and they can chose to abort it if doesn't make sense.
  StrCpy $0 0
  wix_loop:
    EnumRegKey $1 HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall" $0
    StrCmp $1 "" wix_loop_done ; Exit loop if there is no more keys to loop on
    IntOp $0 $0 + 1
    ReadRegStr $R0 HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\$1" "DisplayName"
    ReadRegStr $R1 HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\$1" "Publisher"
    StrCmp "$R0$R1" "${PRODUCTNAME}${MANUFACTURER}" 0 wix_loop
    ReadRegStr $R0 HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\$1" "UninstallString"
    ${StrCase} $R1 $R0 "L"
    ${StrLoc} $R0 $R1 "msiexec" ">"
    StrCmp $R0 0 0 wix_loop_done
    StrCpy $WixMode 1
    StrCpy $R6 "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\$1"
    Goto compare_version
  wix_loop_done:

  ; Check if there is an existing installation, if not, abort the reinstall page
  ReadRegStr $R0 SHCTX "${UNINSTKEY}" ""
  ReadRegStr $R1 SHCTX "${UNINSTKEY}" "UninstallString"

  ; A previous-brand installation counts as an existing installation: the
  ; upgrade has to uninstall it instead of silently installing a second
  ; product next to the old one.
  ${If} "$R0$R1" == ""
  ${AndIf} $FluxLegacyInstalled = 0
    Abort
  ${EndIf}

  ; Compare this installar version with the existing installation
  ; and modify the messages presented to the user accordingly
  compare_version:
  StrCpy $R4 "$(older)"
  ${If} $WixMode = 1
    ReadRegStr $R0 HKLM "$R6" "DisplayVersion"
  ${Else}
    ReadRegStr $R0 SHCTX "${UNINSTKEY}" "DisplayVersion"
    ${If} $R0 == ""
    ${AndIf} $FluxLegacyInstalled = 1
      ; The current brand is not installed: compare against the version of the
      ; previous brand instead.
      StrCpy $R0 $FluxLegacyVersion
    ${EndIf}
  ${EndIf}
  ${IfThen} $R0 == "" ${|} StrCpy $R4 "$(unknown)" ${|}

  nsis_tauri_utils::SemverCompare "${VERSION}" $R0
  Pop $R0
  ; Reinstalling the same version
  ${If} $R0 = 0
    StrCpy $R1 "$(alreadyInstalledLong)"
    StrCpy $R2 "$(addOrReinstall)"
    StrCpy $R3 "$(uninstallApp)"
    !insertmacro MUI_HEADER_TEXT "$(alreadyInstalled)" "$(chooseMaintenanceOption)"
  ; Upgrading
  ${ElseIf} $R0 = 1
    StrCpy $R1 "$(olderOrUnknownVersionInstalled)"
    StrCpy $R2 "$(uninstallBeforeInstalling)"
    StrCpy $R3 "$(dontUninstall)"
    !insertmacro MUI_HEADER_TEXT "$(alreadyInstalled)" "$(choowHowToInstall)"
  ; Downgrading
  ${ElseIf} $R0 = -1
    StrCpy $R1 "$(newerVersionInstalled)"
    StrCpy $R2 "$(uninstallBeforeInstalling)"
    !if "${ALLOWDOWNGRADES}" == "true"
      StrCpy $R3 "$(dontUninstall)"
    !else
      StrCpy $R3 "$(dontUninstallDowngrade)"
    !endif
    !insertmacro MUI_HEADER_TEXT "$(alreadyInstalled)" "$(choowHowToInstall)"
  ${Else}
    Abort
  ${EndIf}

  ; Skip showing the page if passive
  ;
  ; Note that we don't call this earlier at the beginning
  ; of this function because we need to populate some variables
  ; related to current installed version if detected and whether
  ; we are downgrading or not.
  ${If} $PassiveMode = 1
    Call PageLeaveReinstall
  ${Else}
    nsDialogs::Create 1018
    Pop $R4
    ${IfThen} $(^RTL) = 1 ${|} nsDialogs::SetRTL $(^RTL) ${|}

    ${NSD_CreateLabel} 0 0 100% 24u $R1
    Pop $R1

    ${NSD_CreateRadioButton} 30u 50u -30u 8u $R2
    Pop $R2
    ${NSD_OnClick} $R2 PageReinstallUpdateSelection

    ${NSD_CreateRadioButton} 30u 70u -30u 8u $R3
    Pop $R3
    ; Disable this radio button if downgrading and downgrades are disabled
    !if "${ALLOWDOWNGRADES}" == "false"
      ${IfThen} $R0 = -1 ${|} EnableWindow $R3 0 ${|}
    !endif
    ${NSD_OnClick} $R3 PageReinstallUpdateSelection

    ; Check the first radio button if this the first time
    ; we enter this page or if the second button wasn't
    ; selected the last time we were on this page
    ${If} $ReinstallPageCheck <> 2
      SendMessage $R2 ${BM_SETCHECK} ${BST_CHECKED} 0
    ${Else}
      SendMessage $R3 ${BM_SETCHECK} ${BST_CHECKED} 0
    ${EndIf}

    ${NSD_SetFocus} $R2
    nsDialogs::Show
  ${EndIf}
FunctionEnd
Function PageReinstallUpdateSelection
  ${NSD_GetState} $R2 $R1
  ${If} $R1 == ${BST_CHECKED}
    StrCpy $ReinstallPageCheck 1
  ${Else}
    StrCpy $ReinstallPageCheck 2
  ${EndIf}
FunctionEnd
Function PageLeaveReinstall
  ${NSD_GetState} $R2 $R1

  ; If migrating from Wix, always uninstall
  ${If} $WixMode = 1
    Goto reinst_uninstall
  ${EndIf}

  ; In update mode, always proceeds without uninstalling
  ${If} $UpdateMode = 1
    Goto reinst_done
  ${EndIf}

  ; $R0 holds whether same(0)/upgrading(1)/downgrading(-1) version
  ; $R1 holds the radio buttons state:
  ;   1 => first choice was selected
  ;   0 => second choice was selected
  ${If} $R0 = 0 ; Same version, proceed
    ${If} $R1 = 1              ; User chose to add/reinstall
      Goto reinst_done
    ${Else}                    ; User chose to uninstall
      Goto reinst_uninstall
    ${EndIf}
  ${ElseIf} $R0 = 1 ; Upgrading
    ${If} $R1 = 1              ; User chose to uninstall
      Goto reinst_uninstall
    ${Else}
      Goto reinst_done         ; User chose NOT to uninstall
    ${EndIf}
  ${ElseIf} $R0 = -1 ; Downgrading
    ${If} $R1 = 1              ; User chose to uninstall
      Goto reinst_uninstall
    ${Else}
      Goto reinst_done         ; User chose NOT to uninstall
    ${EndIf}
  ${EndIf}

  reinst_uninstall:
    HideWindow
    ClearErrors

    ${If} $WixMode = 1
      ReadRegStr $R1 HKLM "$R6" "UninstallString"
      ExecWait '$R1' $0
    ${Else}
      ReadRegStr $4 SHCTX "${MANUPRODUCTKEY}" ""
      ReadRegStr $R1 SHCTX "${UNINSTKEY}" "UninstallString"

      ; -------------------------------------------------------------------
      ; FluxFile cross-brand: when the current brand is not installed but the
      ; previous brand is, the thing to uninstall is the PREVIOUS one.
      ; ${UNINSTKEY} / ${MANUPRODUCTKEY} are derived from ${PRODUCTNAME}, so
      ; after the rename they no longer point at the previous installation.
      ; -------------------------------------------------------------------
      ${If} "$R1" == ""
      ${AndIf} $FluxLegacyInstalled = 1
        StrCpy $R1 "$FluxLegacyUninstallString"
        StrCpy $4 "$FluxLegacyInstDir"
        StrCpy $FluxLegacyUninstalling 1
      ${EndIf}
      ; -------------------------------------------------------------------
      ; AFM PATCH (2026-11-05) - the legacy uninstaller must ALWAYS be started
      ; in update mode, so an upgrade never removes the taskbar pin.
      ;
      ; Root cause of "the pinned taskbar icon disappears after every update":
      ; the uninstaller of the already installed version was started WITHOUT
      ; /UPDATE. Its own $UpdateMode therefore stayed 0 and its uninstall
      ; section ran the "remove shortcuts if not updating" block, which calls
      ; DeleteAppUserModelId and UnpinShortcut and deletes the .lnk files.
      ; The pinned taskbar item points at the start menu shortcut, so it was
      ; dropped as well.
      ;
      ; The previous version of this line appended /UPDATE only when the NEW
      ; installer itself had been started with /UPDATE ($UpdateMode = 1). That
      ; branch is never taken on a real upgrade: $UpdateMode = 1 makes the new
      ; installer skip the uninstall step entirely (see PageLeaveReinstall
      ; above), so the legacy uninstaller is never started at all. The
      ; condition was dead code and the pin was always removed.
      ;
      ; The fix: always pass /UPDATE to the legacy uninstaller. It parses the
      ; flag in un.onInit and sets its own $UpdateMode = 1, which keeps the
      ; "remove shortcuts if not updating" block skipped. The legacy
      ; uninstaller still removes the program files, so the upgrade itself
      ; keeps working. A standalone uninstall (uninstall.exe started by the
      ; user) does not go through this code path and still unpins normally.
      ; -------------------------------------------------------------------
      StrCpy $R1 "$R1 /UPDATE" ; append /UPDATE
      ${IfThen} $PassiveMode = 1 ${|} StrCpy $R1 "$R1 /P" ${|} ; append /P
      ; FluxFile fix (2026-12-09): only pass the uninstall directory when it
      ; is actually known. With an empty value the command line would carry a
      ; malformed "_?=" argument, and the legacy uninstaller would fall back
      ; to its own compiled-in install directory instead.
      ${If} $4 != ""
        StrCpy $R1 "$R1 _?=$4" ; append uninstall directory
      ${EndIf}

      ; -------------------------------------------------------------------
      ; AFM PATCH (2026-10-29) - an upgrade must not die on a running app.
      ;
      ; Upstream Tauri calls the OLD uninstaller here and then trusts its exit
      ; code. The old uninstaller is an already published binary that cannot
      ; be changed, and its PREUNINSTALL hook only *requests* the termination
      ; of the application. About two seconds later the old uninstaller asks
      ; the Windows Restart Manager whether anything still uses the installed
      ; binary, gets a positive answer, shows "the application is running,
      ; click OK to terminate it", and when the graceful shutdown fails it
      ; aborts with a non-zero exit code -> the setup treats the uninstall as
      ; failed -> the whole upgrade fails.
      ;
      ; The fix has to happen on THIS side, because the old uninstaller is
      ; already out in the wild: close the application and PROVE that the
      ; binary is released (exclusive open) BEFORE the old uninstaller runs.
      ; Then the old uninstaller finds nothing to kill, the Restart Manager
      ; finds nothing to report, and it never asks the user anything.
      ;
      ; The hook is optional on purpose: if the hooks file does not define it,
      ; the template still compiles (the upgrade then behaves like upstream).
      ; -------------------------------------------------------------------
      !ifdef AFM_HOOK_PRELEGACY_UNINSTALL
        !insertmacro NSIS_HOOK_PRELEGACY_UNINSTALL
      !endif

      ; -------------------------------------------------------------------
      ; FluxFile cross-brand: back up the previous profile data BEFORE the
      ; previous uninstaller runs. That uninstaller owns the old app data
      ; folder and may clear it, and the migration (Rust side) can only run
      ; afterwards -- so the backup has to happen here, on the installer side.
      ; -------------------------------------------------------------------
      ${If} $FluxLegacyUninstalling = 1
        Call FluxBackupLegacyAppData
      ${EndIf}

      ; -------------------------------------------------------------------
      ; FluxFile fix (2026-12-09): clear the NSIS error flag right before
      ; ExecWait.
      ;
      ; Why: reading a registry key that does not exist sets the global NSIS
      ; error flag, and no later successful command resets it. On a
      ; cross-brand upgrade the two ReadRegStr calls above look for the NEW
      ; brand's keys (Software\kizemo\FluxFile and its Uninstall key), which
      ; by definition do not exist yet -> the error flag is set. ExecWait
      ; then returned the real exit code 0, but the stale flag made the
      ; template overwrite it with 2 -> "Unable to uninstall" + Abort.
      ; Same-brand upgrades never hit this (both ReadRegStr calls succeed),
      ; which is why the 4.0.4 -> 4.0.5 upgrade worked.
      ;
      ; Clearing here separates the two error sources: "the new brand's
      ; registry keys are absent" vs "the old uninstaller really failed".
      ; -------------------------------------------------------------------
      ClearErrors
      ExecWait '$R1' $0
    ${EndIf}

    BringToFront

    ${IfThen} ${Errors} ${|} StrCpy $0 2 ${|} ; ExecWait failed, set fake exit code
    ; -------------------------------------------------------------------
    ; FluxFile (2026-12-09): durable evidence of the uninstall decision.
    ; DetailPrint is not persisted anywhere, so the decision (which
    ; uninstaller ran, with which exit code) is appended to
    ; %TEMP%\fluxfile-upgrade.log.
    ; -------------------------------------------------------------------
    StrCpy $FluxLogLine "uninstall legacy=$FluxLegacyUninstalling exit=$0 cmd='$R1'"
    Call FluxAppendUpgradeLog

    ; -------------------------------------------------------------------
    ; FluxFile fix (2026-12-09): the "did the uninstall really finish" probe
    ; has to look at the binary of the installation that was uninstalled.
    ;
    ; Upstream checks $INSTDIR\<new brand>.exe. On a cross-brand upgrade the
    ; new brand was never installed into $INSTDIR, so that file cannot exist
    ; and the check has no discriminating power. The old main binary is the
    ; one that must be gone once the uninstall succeeded.
    ; -------------------------------------------------------------------
    ${If} $FluxLegacyUninstalling = 1
      StrCpy $R8 "$4\${LEGACYMAINBINARYNAME}"
    ${Else}
      StrCpy $R8 "$INSTDIR\${MAINBINARYNAME}.exe"
    ${EndIf}

    ; -------------------------------------------------------------------
    ; FluxFile (2026-12-09): the probe result is logged as well -- it is
    ; the only proof that the previous installation really went away.
    ; -------------------------------------------------------------------
    ${If} ${FileExists} "$R8"
      StrCpy $FluxLogLine "uninstall probe=still-present path='$R8'"
    ${Else}
      StrCpy $FluxLogLine "uninstall probe=gone path='$R8'"
    ${EndIf}
    Call FluxAppendUpgradeLog
    ; -------------------------------------------------------------------
    ; FluxFile fix (2026-12-09, layer 3): the exit code of the PREVIOUS
    ; brand's uninstaller cannot decide success, so the decision is taken
    ; from the observable ground truth -- is the main binary of the
    ; installation that was uninstalled still on disk?
    ;
    ; Why the exit code is not usable:
    ;   * a released uninstaller may delete or re-exec itself and return
    ;     non-zero even though the uninstall worked;
    ;   * $0 is a shared template register. Anything running between
    ;     ExecWait and this check can replace it -- this file's own upgrade
    ;     log did exactly that, because FileOpen writes a file HANDLE into
    ;     the variable it is given. $0 then held a handle, $0 <> 0
    ;     became always true, and a successful uninstall still showed
    ;     "Unable to uninstall". All Flux* helpers now keep their state in
    ;     their own Var (FluxFileHandle, FluxLogLine, ...), so it cannot
    ;     happen again.
    ;
    ; The exit code is still used where it is meaningful:
    ;   * 1602 - the WiX (MSI) uninstaller was cancelled by the user;
    ;   * 1    - the NSIS uninstaller was cancelled by the user.
    ; -------------------------------------------------------------------
    ${If} $R8 == ""
      ; Nothing to observe (the uninstall string carried no directory):
      ; keep the upstream exit-code behaviour.
      ${If} $0 <> 0
        MessageBox MB_ICONEXCLAMATION "$(unableToUninstall)"
        Abort
      ${EndIf}
    ${EndIf}
    ${If} ${FileExists} "$R8"
      ; User cancelled wix uninstaller? return to select un/reinstall page
      ${If} $WixMode = 1
      ${AndIf} $0 = 1602
        Abort
      ${EndIf}

      ; User cancelled NSIS uninstaller? return to select un/reinstall page
      ${If} $0 = 1
        Abort
      ${EndIf}

      ; Other errors? show generic error message and return to select un/reinstall page
      MessageBox MB_ICONEXCLAMATION "$(unableToUninstall)"
      Abort
    ${EndIf}

    ; -------------------------------------------------------------------
    ; FluxFile cross-brand: remove the previous brand's registry entries.
    ; The previous uninstaller removes its own uninstall key, but the MANU key
    ; only goes away when the user ticked "delete app data", so it would
    ; survive and keep pointing at the old install directory.
    ; Only done when the previous uninstaller actually ran and succeeded.
    ; -------------------------------------------------------------------
    ${If} $FluxLegacyUninstalling = 1
      DeleteRegKey HKLM "${LEGACYUNINSTKEY}"
      DeleteRegKey HKCU "${LEGACYUNINSTKEY}"
      DeleteRegKey HKLM "${LEGACYMANUPRODUCTKEY}"
      DeleteRegKey HKCU "${LEGACYMANUPRODUCTKEY}"
    ${EndIf}
  reinst_done:
FunctionEnd

; 5. Choose install directory page
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
!insertmacro MUI_PAGE_DIRECTORY

; 6. Start menu shortcut page
Var AppStartMenuFolder
!if "${STARTMENUFOLDER}" != ""
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !define MUI_STARTMENUPAGE_DEFAULTFOLDER "${STARTMENUFOLDER}"
!else
  !define MUI_PAGE_CUSTOMFUNCTION_PRE Skip
!endif
!insertmacro MUI_PAGE_STARTMENU Application $AppStartMenuFolder

; 7. Installation page
!insertmacro MUI_PAGE_INSTFILES

; 8. Finish page
;
; Don't auto jump to finish page after installation page,
; because the installation page has useful info that can be used debug any issues with the installer.
!define MUI_FINISHPAGE_NOAUTOCLOSE
; Use show readme button in the finish page as a button create a desktop shortcut
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(createDesktop)"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION CreateOrUpdateDesktopShortcut
; Show run app after installation.
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_FUNCTION RunMainBinary
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
!insertmacro MUI_PAGE_FINISH

Function RunMainBinary
  nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
FunctionEnd

; Uninstaller Pages
; 1. Confirm uninstall page
Var DeleteAppDataCheckbox
Var DeleteAppDataCheckboxState
!define /ifndef WS_EX_LAYOUTRTL         0x00400000
!define MUI_PAGE_CUSTOMFUNCTION_SHOW un.ConfirmShow
Function un.ConfirmShow ; Add add a `Delete app data` check box
  ; $1 inner dialog HWND
  ; $2 window DPI
  ; $3 style
  ; $4 x
  ; $5 y
  ; $6 width
  ; $7 height
  FindWindow $1 "#32770" "" $HWNDPARENT ; Find inner dialog
  System::Call "user32::GetDpiForWindow(p r1) i .r2"
  ${If} $(^RTL) = 1
    StrCpy $3 "${__NSD_CheckBox_EXSTYLE} | ${WS_EX_LAYOUTRTL}"
    IntOp $4 50 * $2
  ${Else}
    StrCpy $3 "${__NSD_CheckBox_EXSTYLE}"
    IntOp $4 0 * $2
  ${EndIf}
  IntOp $5 100 * $2
  IntOp $6 400 * $2
  IntOp $7 25 * $2
  IntOp $4 $4 / 96
  IntOp $5 $5 / 96
  IntOp $6 $6 / 96
  IntOp $7 $7 / 96
  System::Call 'user32::CreateWindowEx(i r3, w "${__NSD_CheckBox_CLASS}", w "$(deleteAppData)", i ${__NSD_CheckBox_STYLE}, i r4, i r5, i r6, i r7, p r1, i0, i0, i0) i .s'
  Pop $DeleteAppDataCheckbox
  SendMessage $HWNDPARENT ${WM_GETFONT} 0 0 $1
  SendMessage $DeleteAppDataCheckbox ${WM_SETFONT} $1 1
FunctionEnd
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE un.ConfirmLeave
Function un.ConfirmLeave
  SendMessage $DeleteAppDataCheckbox ${BM_GETCHECK} 0 0 $DeleteAppDataCheckboxState
FunctionEnd
!define MUI_PAGE_CUSTOMFUNCTION_PRE un.SkipIfPassive
!insertmacro MUI_UNPAGE_CONFIRM

; 2. Uninstalling Page
!insertmacro MUI_UNPAGE_INSTFILES

;Languages
{{#each languages}}
!insertmacro MUI_LANGUAGE "{{this}}"
{{/each}}
!insertmacro MUI_RESERVEFILE_LANGDLL
{{#each language_files}}
  !include "{{this}}"
{{/each}}

Function .onInit
  ; ---------------------------------------------------------------------
  ; 2026-10-29 早期安装守卫（版本守卫）。
  ;
  ; 这是模板里**唯一**能在向导页出现之前拿到控制权的位置：会话界面里
  ; 带着 setup.exe 附件，宿主每次重新渲染都会「自动打开」它，于是每次
  ; 都弹一次安装向导。同版本 / 更旧的包在里静默退出，一个窗口都不弹。
  ;
  ; 完整说明见 hooks.nsh 里的 AFM_HOOK_EARLYINIT。
  ;
  ; 用 !ifdef 包一层：hooks.nsh 缺失时模板仍然能编译，退回上游行为。
  ; ---------------------------------------------------------------------
  !ifdef AFM_HOOK_EARLYINIT
    StrCpy $AlphaGuardInstallerVersion "${VERSION}"
    StrCpy $AlphaGuardUninstKey "${UNINSTKEY}"
    !insertmacro NSIS_HOOK_EARLYINIT
  !endif

  ${GetOptions} $CMDLINE "/P" $PassiveMode
  ${IfNot} ${Errors}
    StrCpy $PassiveMode 1
  ${EndIf}

  ${GetOptions} $CMDLINE "/NS" $NoShortcutMode
  ${IfNot} ${Errors}
    StrCpy $NoShortcutMode 1
  ${EndIf}

  ${GetOptions} $CMDLINE "/UPDATE" $UpdateMode
  ${IfNot} ${Errors}
    StrCpy $UpdateMode 1
  ${EndIf}

  !if "${DISPLAYLANGUAGESELECTOR}" == "true"
    !insertmacro MUI_LANGDLL_DISPLAY
  !endif

  !insertmacro SetContext

  ${If} $INSTDIR == "${PLACEHOLDER_INSTALL_DIR}"
    ; Set default install location
    !if "${INSTALLMODE}" == "perMachine"
      ; Default install directory (2026-12-09): D:\Program Files\FluxFile.
      ; The C: drive is used when D: is not present on this machine.
      ; The whole decision lives in FluxComputePreferredInstallDir so that
      ; the same value can be reused when a previous-brand directory has
      ; to be refused later on.
      Call FluxComputePreferredInstallDir
      StrCpy $INSTDIR $FluxPreferredInstallDir
    !else if "${INSTALLMODE}" == "currentUser"
      StrCpy $INSTDIR "$LOCALAPPDATA\${PRODUCTNAME}"
    !endif

    Call RestorePreviousInstallLocation
  ${EndIf}


  !if "${INSTALLMODE}" == "both"
    !insertmacro MULTIUSER_INIT
  !endif
FunctionEnd


Section EarlyChecks
  ; Abort silent installer if downgrades is disabled
  !if "${ALLOWDOWNGRADES}" == "false"
  ${If} ${Silent}
    ; If downgrading
    ${If} $R0 = -1
      System::Call 'kernel32::AttachConsole(i -1)i.r0'
      ${If} $0 <> 0
        System::Call 'kernel32::GetStdHandle(i -11)i.r0'
        System::call 'kernel32::SetConsoleTextAttribute(i r0, i 0x0004)' ; set red color
        FileWrite $0 "$(silentDowngrades)"
      ${EndIf}
      Abort
    ${EndIf}
  ${EndIf}
  !endif

SectionEnd

Section WebView2
  ; Check if Webview2 is already installed and skip this section
  ${If} ${RunningX64}
    ReadRegStr $4 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\${WEBVIEW2APPGUID}" "pv"
  ${Else}
    ReadRegStr $4 HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\${WEBVIEW2APPGUID}" "pv"
  ${EndIf}
  ${If} $4 == ""
    ReadRegStr $4 HKCU "SOFTWARE\Microsoft\EdgeUpdate\Clients\${WEBVIEW2APPGUID}" "pv"
  ${EndIf}

  ${If} $4 == ""
    ; Webview2 installation
    ;
    ; Skip if updating
    ${If} $UpdateMode <> 1
      !if "${INSTALLWEBVIEW2MODE}" == "downloadBootstrapper"
        Delete "$TEMP\MicrosoftEdgeWebview2Setup.exe"
        DetailPrint "$(webview2Downloading)"
        NSISdl::download "https://go.microsoft.com/fwlink/p/?LinkId=2124703" "$TEMP\MicrosoftEdgeWebview2Setup.exe"
        Pop $0
        ${If} $0 == "success"
          DetailPrint "$(webview2DownloadSuccess)"
        ${Else}
          DetailPrint "$(webview2DownloadError)"
          Abort "$(webview2AbortError)"
        ${EndIf}
        StrCpy $6 "$TEMP\MicrosoftEdgeWebview2Setup.exe"
        Goto install_webview2
      !endif

      !if "${INSTALLWEBVIEW2MODE}" == "embedBootstrapper"
        Delete "$TEMP\MicrosoftEdgeWebview2Setup.exe"
        File "/oname=$TEMP\MicrosoftEdgeWebview2Setup.exe" "${WEBVIEW2BOOTSTRAPPERPATH}"
        DetailPrint "$(installingWebview2)"
        StrCpy $6 "$TEMP\MicrosoftEdgeWebview2Setup.exe"
        Goto install_webview2
      !endif

      !if "${INSTALLWEBVIEW2MODE}" == "offlineInstaller"
        Delete "$TEMP\MicrosoftEdgeWebView2RuntimeInstaller.exe"
        File "/oname=$TEMP\MicrosoftEdgeWebView2RuntimeInstaller.exe" "${WEBVIEW2INSTALLERPATH}"
        DetailPrint "$(installingWebview2)"
        StrCpy $6 "$TEMP\MicrosoftEdgeWebView2RuntimeInstaller.exe"
        Goto install_webview2
      !endif

      Goto webview2_done

      install_webview2:
        DetailPrint "$(installingWebview2)"
        ; $6 holds the path to the webview2 installer
        ExecWait "$6 ${WEBVIEW2INSTALLERARGS} /install" $1
        ${If} $1 = 0
          DetailPrint "$(webview2InstallSuccess)"
        ${Else}
          DetailPrint "$(webview2InstallError)"
          Abort "$(webview2AbortError)"
        ${EndIf}
      webview2_done:
    ${EndIf}
  ${Else}
    !if "${MINIMUMWEBVIEW2VERSION}" != ""
      ${VersionCompare} "${MINIMUMWEBVIEW2VERSION}" "$4" $R0
      ${If} $R0 = 1
        update_webview:
          DetailPrint "$(installingWebview2)"
          ${If} ${RunningX64}
            ReadRegStr $R1 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate" "path"
          ${Else}
            ReadRegStr $R1 HKLM "SOFTWARE\Microsoft\EdgeUpdate" "path"
          ${EndIf}
          ${If} $R1 == ""
            ReadRegStr $R1 HKCU "SOFTWARE\Microsoft\EdgeUpdate" "path"
          ${EndIf}
          ${If} $R1 != ""
            ; Chromium updater docs: https://source.chromium.org/chromium/chromium/src/+/main:docs/updater/user_manual.md
            ; Modified from "HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Microsoft EdgeWebView\ModifyPath"
            ExecWait `"$R1" /install appguid=${WEBVIEW2APPGUID}&needsadmin=true` $1
            ${If} $1 = 0
              DetailPrint "$(webview2InstallSuccess)"
            ${Else}
              MessageBox MB_ICONEXCLAMATION|MB_ABORTRETRYIGNORE "$(webview2InstallError)" IDIGNORE ignore IDRETRY update_webview
              Quit
              ignore:
            ${EndIf}
          ${EndIf}
      ${EndIf}
    !endif
  ${EndIf}
SectionEnd

Section Install
  ; Refuse a previous-brand install directory before a single file is
  ; written to disk.
  Call FluxRejectLegacyInstallDir

  SetOutPath $INSTDIR

  !ifmacrodef NSIS_HOOK_PREINSTALL
    !insertmacro NSIS_HOOK_PREINSTALL
    ; The PREINSTALL hook re-points $INSTDIR at the directory recorded in
    ; the registry and re-issues SetOutPath, so the refusal above (which
    ; runs before the hook) can be bypassed. On a machine upgraded from the
    ; previous brand that record still points at the previous brand folder.
    ; Refuse it again here and re-issue SetOutPath so every payload file
    ; lands in the corrected directory.
    Call FluxRejectLegacyInstallDir
    SetOutPath $INSTDIR
  !endif

  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"

  ; Copy main executable
  File "${MAINBINARYSRCPATH}"

  ; Copy resources
  {{#each resources_dirs}}
    CreateDirectory "$INSTDIR\\{{this}}"
  {{/each}}
  {{#each resources}}
    File /a "/oname={{this.[1]}}" "{{no-escape @key}}"
  {{/each}}

  ; Copy external binaries
  {{#each binaries}}
    File /a "/oname={{this}}" "{{no-escape @key}}"
  {{/each}}

  ; Create file associations
  {{#each file_associations as |association| ~}}
    {{#each association.ext as |ext| ~}}
       !insertmacro APP_ASSOCIATE "{{ext}}" "{{or association.name ext}}" "{{association-description association.description ext}}" "$INSTDIR\${MAINBINARYNAME}.exe,0" "Open with ${PRODUCTNAME}" "$INSTDIR\${MAINBINARYNAME}.exe $\"%1$\""
    {{/each}}
  {{/each}}

  ; Register deep links
  {{#each deep_link_protocols as |protocol| ~}}
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}" "URL Protocol" ""
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}" "" "URL:${BUNDLEID} protocol"
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}\DefaultIcon" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0"
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}\shell\open\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
  {{/each}}

  ; Create uninstaller
  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; Save $INSTDIR in registry for future installations
  WriteRegStr SHCTX "${MANUPRODUCTKEY}" "" $INSTDIR

  !if "${INSTALLMODE}" == "both"
    ; Save install mode to be selected by default for the next installation such as updating
    ; or when uninstalling
    WriteRegStr SHCTX "${UNINSTKEY}" $MultiUser.InstallMode 1
  !endif

  ; Remove old main binary if it doesn't match new main binary name
  ReadRegStr $OldMainBinaryName SHCTX "${UNINSTKEY}" "MainBinaryName"
  ${If} $OldMainBinaryName != ""
  ${AndIf} $OldMainBinaryName != "${MAINBINARYNAME}.exe"
    Delete "$INSTDIR\$OldMainBinaryName"
  ${EndIf}

  ; Save current MAINBINARYNAME for future updates
  WriteRegStr SHCTX "${UNINSTKEY}" "MainBinaryName" "${MAINBINARYNAME}.exe"

  ; Registry information for add/remove programs
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayName" "${PRODUCTNAME}"
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayIcon" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\""
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr SHCTX "${UNINSTKEY}" "Publisher" "${MANUFACTURER}"
  WriteRegStr SHCTX "${UNINSTKEY}" "InstallLocation" "$\"$INSTDIR$\""
  WriteRegStr SHCTX "${UNINSTKEY}" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
  WriteRegDWORD SHCTX "${UNINSTKEY}" "NoModify" "1"
  WriteRegDWORD SHCTX "${UNINSTKEY}" "NoRepair" "1"

  ${GetSize} "$INSTDIR" "/M=uninstall.exe /S=0K /G=0" $0 $1 $2
  IntOp $0 $0 + ${ESTIMATEDSIZE}
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD SHCTX "${UNINSTKEY}" "EstimatedSize" "$0"

  !if "${HOMEPAGE}" != ""
    WriteRegStr SHCTX "${UNINSTKEY}" "URLInfoAbout" "${HOMEPAGE}"
    WriteRegStr SHCTX "${UNINSTKEY}" "URLUpdateInfo" "${HOMEPAGE}"
    WriteRegStr SHCTX "${UNINSTKEY}" "HelpLink" "${HOMEPAGE}"
  !endif

  ; Create start menu shortcut
  !insertmacro MUI_STARTMENU_WRITE_BEGIN Application
    Call CreateOrUpdateStartMenuShortcut
  !insertmacro MUI_STARTMENU_WRITE_END

  ; Create desktop shortcut for silent and passive installers
  ; because finish page will be skipped
  ${If} $PassiveMode = 1
  ${OrIf} ${Silent}
    Call CreateOrUpdateDesktopShortcut
  ${EndIf}

  !ifmacrodef NSIS_HOOK_POSTINSTALL
    !insertmacro NSIS_HOOK_POSTINSTALL
  !endif

  ; Auto close this page for passive mode
  ${If} $PassiveMode = 1
    SetAutoClose true
  ${EndIf}
SectionEnd

Function .onInstSuccess
  ; Check for `/R` flag only in silent and passive installers because
  ; GUI installer has a toggle for the user to (re)start the app
  ${If} $PassiveMode = 1
  ${OrIf} ${Silent}
    ${GetOptions} $CMDLINE "/R" $R0
    ${IfNot} ${Errors}
      ${GetOptions} $CMDLINE "/ARGS" $R0
      nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" "$R0"
    ${EndIf}
  ${EndIf}
FunctionEnd

Function un.onInit
  !insertmacro SetContext

  !if "${INSTALLMODE}" == "both"
    !insertmacro MULTIUSER_UNINIT
  !endif

  !insertmacro MUI_UNGETLANGUAGE

  ${GetOptions} $CMDLINE "/P" $PassiveMode
  ${IfNot} ${Errors}
    StrCpy $PassiveMode 1
  ${EndIf}

  ${GetOptions} $CMDLINE "/UPDATE" $UpdateMode
  ${IfNot} ${Errors}
    StrCpy $UpdateMode 1
  ${EndIf}
FunctionEnd

Section Uninstall

  !ifmacrodef NSIS_HOOK_PREUNINSTALL
    !insertmacro NSIS_HOOK_PREUNINSTALL
  !endif

  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"

  ; Delete the app directory and its content from disk
  ; Copy main executable
  Delete "$INSTDIR\${MAINBINARYNAME}.exe"

  ; Delete resources
  {{#each resources}}
    Delete "$INSTDIR\\{{this.[1]}}"
  {{/each}}

  ; Delete external binaries
  {{#each binaries}}
    Delete "$INSTDIR\\{{this}}"
  {{/each}}

  ; Delete app associations
  {{#each file_associations as |association| ~}}
    {{#each association.ext as |ext| ~}}
      !insertmacro APP_UNASSOCIATE "{{ext}}" "{{or association.name ext}}"
    {{/each}}
  {{/each}}

  ; Delete deep links
  {{#each deep_link_protocols as |protocol| ~}}
    ReadRegStr $R7 SHCTX "Software\Classes\\{{protocol}}\shell\open\command" ""
    ${If} $R7 == "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
      DeleteRegKey SHCTX "Software\Classes\\{{protocol}}"
    ${EndIf}
  {{/each}}


  ; Delete uninstaller
  Delete "$INSTDIR\uninstall.exe"

  {{#each resources_ancestors}}
  RMDir /REBOOTOK "$INSTDIR\\{{this}}"
  {{/each}}
  RMDir "$INSTDIR"

  ; Remove shortcuts if not updating
  ${If} $UpdateMode <> 1
    !insertmacro DeleteAppUserModelId

    ; Remove start menu shortcut
    !insertmacro MUI_STARTMENU_GETFOLDER Application $AppStartMenuFolder
    !insertmacro IsShortcutTarget "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $0
    ${If} $0 = 1
      !insertmacro UnpinShortcut "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
      Delete "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
      RMDir "$SMPROGRAMS\$AppStartMenuFolder"
    ${EndIf}
    !insertmacro IsShortcutTarget "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $0
    ${If} $0 = 1
      !insertmacro UnpinShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk"
      Delete "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    ${EndIf}
    ; remove the native UI shortcut of the Slint rewrite (batch 118)
    !insertmacro IsShortcutTarget "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME} 原生界面.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $0
    ${If} $0 = 1
      !insertmacro UnpinShortcut "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME} 原生界面.lnk"
      Delete "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME} 原生界面.lnk"
    ${EndIf}
    !insertmacro IsShortcutTarget "$SMPROGRAMS\${PRODUCTNAME} 原生界面.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $0
    ${If} $0 = 1
      !insertmacro UnpinShortcut "$SMPROGRAMS\${PRODUCTNAME} 原生界面.lnk"
      Delete "$SMPROGRAMS\${PRODUCTNAME} 原生界面.lnk"
    ${EndIf}

    ; Remove desktop shortcuts
    !insertmacro IsShortcutTarget "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $0
    ${If} $0 = 1
      !insertmacro UnpinShortcut "$DESKTOP\${PRODUCTNAME}.lnk"
      Delete "$DESKTOP\${PRODUCTNAME}.lnk"
    ${EndIf}
  ${EndIf}

  ; Remove registry information for add/remove programs
  !if "${INSTALLMODE}" == "both"
    DeleteRegKey SHCTX "${UNINSTKEY}"
  !else if "${INSTALLMODE}" == "perMachine"
    DeleteRegKey HKLM "${UNINSTKEY}"
  !else
    DeleteRegKey HKCU "${UNINSTKEY}"
  !endif

  ; Removes the Autostart entry for ${PRODUCTNAME} from the HKCU Run key if it exists.
  ; This ensures the program does not launch automatically after uninstallation if it exists.
  ; If it doesn't exist, it does nothing.
  ; We do this when not updating (to preserve the registry value on updates)
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}"
  ${EndIf}

  ; Delete app data if the checkbox is selected
  ; and if not updating
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    ; Clear the install location $INSTDIR from registry
    DeleteRegKey SHCTX "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty SHCTX "${MANUKEY}"

    ; Clear the install language from registry
    DeleteRegValue HKCU "${MANUPRODUCTKEY}" "Installer Language"
    DeleteRegKey /ifempty HKCU "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty HKCU "${MANUKEY}"

    SetShellVarContext current
    RmDir /r "$APPDATA\${BUNDLEID}"
    RmDir /r "$LOCALAPPDATA\${BUNDLEID}"
  ${EndIf}

  !ifmacrodef NSIS_HOOK_POSTUNINSTALL
    !insertmacro NSIS_HOOK_POSTUNINSTALL
  !endif

  ; Auto close if passive mode or updating
  ${If} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    SetAutoClose true
  ${EndIf}
SectionEnd

Function RestorePreviousInstallLocation
  ; Only the CURRENT brand's MANU key is consulted.
  ;
  ; The previous brand's key (Software\kizemo\Alpha File Manager) used to be
  ; read here as a fallback, and that is exactly what put FluxFile into
  ; "C:\Program Files\Alpha File Manager" when 5.0.0 was installed over the
  ; previous brand: the previous brand's directory was carried over verbatim.
  ; It is deliberately not read any more.
  ReadRegStr $4 SHCTX "${MANUPRODUCTKEY}" ""
  ${If} $4 == ""
    Return
  ${EndIf}

  ; A directory whose last segment is the previous brand's product name is a
  ; cross-brand leftover (the 5.0.0 upgrade wrote the current brand into the
  ; previous brand's folder). Do not reuse it -- fall back to the default
  ; location computed in .onInit. Every other location stays where it is,
  ; including a custom folder the user picked by hand.
  ; FileFunc's signature is GetFileName <path> <resultVar>: the path comes
  ; first. Passing them the other way round silently produced an empty
  ; result, the legacy-name check below never matched, and the old brand
  ; directory was carried over verbatim.
  ${GetFileName} "$4" $FluxPreviousInstallLastSegment
  ${If} $FluxPreviousInstallLastSegment == "${LEGACYPRODUCTNAME}"
    StrCpy $4 ""
  ${EndIf}
  ; Hard comparison fallback: the legacy name may also appear as a whole
  ; path. Comparing the known legacy locations directly does not depend on
  ; the last segment extraction alone.
  ${If} $4 == "$PROGRAMFILES64\${LEGACYPRODUCTNAME}"
    StrCpy $4 ""
  ${EndIf}
  ${If} $4 == "$PROGRAMFILES\${LEGACYPRODUCTNAME}"
    StrCpy $4 ""
  ${EndIf}
  ${If} $4 == "${PREFERREDINSTALLROOT}\${LEGACYPRODUCTNAME}"
    StrCpy $4 ""
  ${EndIf}

  ; Only reuse the recorded location when it survived the legacy check.
  ; An explicit ${If} instead of "StrCmp $4 "" +2 0" keeps the jump
  ; arithmetic out of the picture.
  ${If} $4 != ""
    StrCpy $INSTDIR $4
  ${EndIf}
FunctionEnd

Function FluxComputePreferredInstallDir
  ; Computes the default install directory into $FluxPreferredInstallDir.
  ; Preferred location: D:\Program Files\FluxFile. When the D drive is not
  ; present on this machine the C drive Program Files folder is used.
  ;
  ; Drive detection uses IfFileExists instead of the Win32 drive-type API
  ; reached through System::Call: measured on this machine
  ; (probe: .superpowers/sdd/nsis-install-dir-probe.mjs) that call never
  ; wrote its return value into $r0, so $FluxPreferredDriveType stayed
  ; empty, IntCmp read the empty value as 0 and EVERY install fell back
  ; to the C: drive. IfFileExists with the "*.*" wildcard was measured to
  ; discriminate correctly (D: -> hit, Z: -> miss).
  ;
  ; A drive root that exists but holds no entry at all is treated as
  ; "drive not present" and the C: drive is used.
  !if "${INSTALLMODE}" == "currentUser"
    StrCpy $FluxPreferredInstallDir "$LOCALAPPDATA\${PRODUCTNAME}"
    Return
  !endif

  ; FluxPreferredDriveProbeStart
  StrCpy $FluxPreferredDriveType 0
  IfFileExists "${PREFERREDINSTALLDRIVE}\*.*" 0 FluxPreferredDriveProbeMiss
  StrCpy $FluxPreferredDriveType 1
  FluxPreferredDriveProbeMiss:
  ; FluxPreferredDriveProbeEnd
  IntCmp $FluxPreferredDriveType 0 FluxPreferredInstallDirFallback 0
  StrCpy $FluxPreferredInstallDir "${PREFERREDINSTALLROOT}\${PRODUCTNAME}"
  Return
  FluxPreferredInstallDirFallback:
  ${If} ${RunningX64}
    !if "${ARCH}" == "x64"
      StrCpy $FluxPreferredInstallDir "$PROGRAMFILES64\${PRODUCTNAME}"
    !else if "${ARCH}" == "arm64"
      StrCpy $FluxPreferredInstallDir "$PROGRAMFILES64\${PRODUCTNAME}"
    !else
      StrCpy $FluxPreferredInstallDir "$PROGRAMFILES\${PRODUCTNAME}"
    !endif
  ${Else}
    StrCpy $FluxPreferredInstallDir "$PROGRAMFILES\${PRODUCTNAME}"
  ${EndIf}
FunctionEnd

Function FluxRejectLegacyInstallDir
  ; Last line of defense before anything is written to disk: refuse to
  ; install into a directory that belongs to the previous brand. The
  ; checks are deliberately redundant (last path segment plus whole path
  ; comparison) because the single check inside
  ; RestorePreviousInstallLocation did not stop the 5.0.0 upgrade from
  ; reusing "C:\Program Files\Alpha File Manager".
  ${If} $FluxPreferredInstallDir == ""
    Call FluxComputePreferredInstallDir
  ${EndIf}

  ${GetFileName} "$INSTDIR" $FluxPreviousInstallLastSegment
  ${If} $FluxPreviousInstallLastSegment == "${LEGACYPRODUCTNAME}"
    StrCpy $INSTDIR $FluxPreferredInstallDir
    Return
  ${EndIf}
  ${If} $INSTDIR == "$PROGRAMFILES64\${LEGACYPRODUCTNAME}"
    StrCpy $INSTDIR $FluxPreferredInstallDir
    Return
  ${EndIf}
  ${If} $INSTDIR == "$PROGRAMFILES\${LEGACYPRODUCTNAME}"
    StrCpy $INSTDIR $FluxPreferredInstallDir
    Return
  ${EndIf}
  ${If} $INSTDIR == "${PREFERREDINSTALLROOT}\${LEGACYPRODUCTNAME}"
    StrCpy $INSTDIR $FluxPreferredInstallDir
    Return
  ${EndIf}
FunctionEnd

Function Skip
  Abort
FunctionEnd

Function SkipIfPassive
  ${IfThen} $PassiveMode = 1  ${|} Abort ${|}
FunctionEnd
Function un.SkipIfPassive
  ${IfThen} $PassiveMode = 1  ${|} Abort ${|}
FunctionEnd

Function CreateOrUpdateStartMenuShortcut
  ; Slint native shell (batch 118): a second entry that opens the rewritten UI.
  ; It is created FIRST because the migration branch below returns early when
  ; the old shortcut still points at the previous binary name - the native
  ; entry never existed before, so it must not depend on that branch.
  ${If} $NoShortcutMode = 0
    !if "${STARTMENUFOLDER}" != ""
      CreateDirectory "$SMPROGRAMS\$AppStartMenuFolder"
      CreateShortcut "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME} 原生界面.lnk" "$INSTDIR\${MAINBINARYNAME}.exe" "--native-ui"
      !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME} 原生界面.lnk"
    !else
      CreateShortcut "$SMPROGRAMS\${PRODUCTNAME} 原生界面.lnk" "$INSTDIR\${MAINBINARYNAME}.exe" "--native-ui"
      !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\${PRODUCTNAME} 原生界面.lnk"
    !endif
  ${EndIf}

  ; We used to use product name as MAINBINARYNAME
  ; migrate old shortcuts to target the new MAINBINARYNAME
  StrCpy $R0 0

  !insertmacro IsShortcutTarget "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk" "$INSTDIR\$OldMainBinaryName"
  Pop $0
  ${If} $0 = 1
    !insertmacro SetShortcutTarget "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    StrCpy $R0 1
  ${EndIf}

  !insertmacro IsShortcutTarget "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\$OldMainBinaryName"
  Pop $0
  ${If} $0 = 1
    !insertmacro SetShortcutTarget "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    StrCpy $R0 1
  ${EndIf}

  ${If} $R0 = 1
    Return
  ${EndIf}

  ; Skip creating shortcut if in update mode or no shortcut mode
  ; but always create if migrating from wix
  ${If} $WixMode = 0
    ${If} $UpdateMode = 1
    ${OrIf} $NoShortcutMode = 1
      Return
    ${EndIf}
  ${EndIf}

  !if "${STARTMENUFOLDER}" != ""
    CreateDirectory "$SMPROGRAMS\$AppStartMenuFolder"
    CreateShortcut "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
  !else
    CreateShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\${PRODUCTNAME}.lnk"
  !endif
FunctionEnd

Function CreateOrUpdateDesktopShortcut
  ; We used to use product name as MAINBINARYNAME
  ; migrate old shortcuts to target the new MAINBINARYNAME
  !insertmacro IsShortcutTarget "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\$OldMainBinaryName"
  Pop $0
  ${If} $0 = 1
    !insertmacro SetShortcutTarget "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Return
  ${EndIf}

  ; Skip creating shortcut if in update mode or no shortcut mode
  ; but always create if migrating from wix
  ${If} $WixMode = 0
    ${If} $UpdateMode = 1
    ${OrIf} $NoShortcutMode = 1
      Return
    ${EndIf}
  ${EndIf}

  CreateShortcut "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
  !insertmacro SetLnkAppUserModelId "$DESKTOP\${PRODUCTNAME}.lnk"
FunctionEnd
