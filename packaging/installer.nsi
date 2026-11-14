; byte-pass Windows installer (NSIS 3 / Unicode)
; Build through scripts/package-windows.ps1, which supplies the defines below.

Unicode true
SetCompressor /SOLID lzma

!include "MUI2.nsh"

!ifndef APP_VERSION
  !define APP_VERSION "0.1.0"
!endif
!ifndef APP_VERSION4
  !define APP_VERSION4 "0.1.0.0"
!endif
!ifndef APP_EXE
  !error "APP_EXE is required (path to byte-pass-gpui.exe)"
!endif
!ifndef DOCS_DIR
  !error "DOCS_DIR is required (path to the built VitePress docs)"
!endif
!ifndef ICON
  !error "ICON is required (path to icon.ico)"
!endif
!ifndef OUT_FILE
  !error "OUT_FILE is required (path to the installer exe)"
!endif
!ifndef ESTIMATED_KB
  !define ESTIMATED_KB 14242
!endif

!define APP_NAME "byte-pass"
!define APP_PUBLISHER "cicbyte"
!define APP_EXE_NAME "byte-pass-gpui.exe"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\byte-pass"
!define UNINSTALLER_NAME "Uninstall byte-pass.exe"

Name "${APP_NAME}"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\byte-pass"
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"
RequestExecutionLevel user
BrandingText "${APP_NAME} ${APP_VERSION}"

VIProductVersion "${APP_VERSION4}"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "FileDescription" "${APP_NAME} installer"
VIAddVersionKey "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey "FileVersion" "${APP_VERSION}"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"
VIAddVersionKey "LegalCopyright" "Copyright (C) cicbyte"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE_NAME}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "SimpChinese"

; The app locks its own exe and docs while running: ask the user to exit first.
Function .onInit
  check_running_install:
    nsExec::ExecToStack 'cmd.exe /C tasklist /NH /FI "IMAGENAME eq byte-pass-gpui.exe" | find /I "byte-pass-gpui.exe"'
    Pop $0
    Pop $1
    StrCmp $0 "0" 0 not_running_install
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "byte-pass is running. Please exit it (tray icon -> Exit), then click Retry to continue." IDRETRY check_running_install
    Abort
  not_running_install:
FunctionEnd

Section "byte-pass" SecMain
  SectionIn RO
  SetOverwrite on

  SetOutPath "$INSTDIR"
  File "${APP_EXE}"

  SetOutPath "$INSTDIR\docs"
  File /r "${DOCS_DIR}\*.*"

  WriteUninstaller "$INSTDIR\${UNINSTALLER_NAME}"

  CreateDirectory "$SMPROGRAMS\byte-pass"
  CreateShortCut "$SMPROGRAMS\byte-pass\byte-pass.lnk" "$INSTDIR\${APP_EXE_NAME}" "" "$INSTDIR\${APP_EXE_NAME}" 0
  CreateShortCut "$SMPROGRAMS\byte-pass\Uninstall byte-pass.lnk" "$INSTDIR\${UNINSTALLER_NAME}"
  CreateShortCut "$DESKTOP\byte-pass.lnk" "$INSTDIR\${APP_EXE_NAME}" "" "$INSTDIR\${APP_EXE_NAME}" 0

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE_NAME},0"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\${UNINSTALLER_NAME}"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\${UNINSTALLER_NAME}" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" ${ESTIMATED_KB}
SectionEnd

Function un.onInit
  check_running_uninstall:
    nsExec::ExecToStack 'cmd.exe /C tasklist /NH /FI "IMAGENAME eq byte-pass-gpui.exe" | find /I "byte-pass-gpui.exe"'
    Pop $0
    Pop $1
    StrCmp $0 "0" 0 not_running_uninstall
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "byte-pass is running. Please exit it (tray icon -> Exit), then click Retry to continue." IDRETRY check_running_uninstall
    Abort
  not_running_uninstall:
FunctionEnd

Section "Uninstall"
  Delete "$DESKTOP\byte-pass.lnk"
  Delete "$SMPROGRAMS\byte-pass\byte-pass.lnk"
  Delete "$SMPROGRAMS\byte-pass\Uninstall byte-pass.lnk"
  RMDir "$SMPROGRAMS\byte-pass"

  ; Only remove files this installer owns. Vault data lives in ~/.cicbyte/apps/byte-pass
  ; and is intentionally left untouched.
  RMDir /r "$INSTDIR\docs"
  RMDir /r "$INSTDIR\${APP_EXE_NAME}.WebView2"
  Delete "$INSTDIR\${APP_EXE_NAME}"
  Delete "$INSTDIR\${UNINSTALLER_NAME}"
  RMDir "$INSTDIR"

  DeleteRegKey HKCU "${UNINSTALL_KEY}"
SectionEnd
