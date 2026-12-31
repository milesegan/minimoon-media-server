Unicode true
!include "MUI2.nsh"
!define APP "Ollumo Media Server"
; The name up to v1.2.2. The folder and registry key keep it, so this replaces an older copy
; and the updater still finds its uninstall entry.
!define OLD_APP "MiniMoon Media Server"
!define EXE "ollumo-media-server-gui.exe"
; The program's name up to v1.3.0.
!define OLD_EXE "minimoon-media-server-gui.exe"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define APP_ID "com.plastaq.minimoon-media-server"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\${OLD_APP}"
Name "${APP}"
OutFile "..\target\Ollumo-Media-Server-setup.exe"
InstallDir "$LOCALAPPDATA\${OLD_APP}"
RequestExecutionLevel user
!define MUI_ICON "icons\icon.ico"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "Japanese"

Section
  SetOutPath "$INSTDIR"
  ; An older copy that's running can't be deleted, so ask to close it first.
  StrCpy $0 "$INSTDIR\${OLD_EXE}"
  delete_old:
  ClearErrors
  Delete "$0"
  IfErrors 0 deleted_old
    MessageBox MB_RETRYCANCEL|MB_ICONSTOP "$(^FileError_NoIgnore)" /SD IDCANCEL IDRETRY delete_old
    Abort
  deleted_old:
  File "..\target\release\${EXE}"
  ; Opening at login names the program, so keep that working.
  ReadRegStr $0 HKCU "${RUN}" "${APP_ID}"
  StrCmp $0 '"$INSTDIR\${OLD_EXE}" --hidden' 0 +2
    WriteRegStr HKCU "${RUN}" "${APP_ID}" '"$INSTDIR\${EXE}" --hidden'
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  Delete "$SMPROGRAMS\${OLD_APP}.lnk"
  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${EXE}"
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\${OLD_APP}.lnk"
  Delete "$SMPROGRAMS\${APP}.lnk"
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL}"
SectionEnd
