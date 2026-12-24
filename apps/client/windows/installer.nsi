; The installer for Windows. `dx bundle` fills in the double braces. It needs no administrator,
; because everything goes into the folders of the current user.
Unicode true
ManifestDPIAware true
RequestExecutionLevel user
!include "MUI2.nsh"

!define ENTRY "Software\Microsoft\Windows\CurrentVersion\Uninstall\{{bundle_id}}"

Name "Analytify"
OutFile "{{output_path}}"
InstallDir "$LOCALAPPDATA\Programs\Analytify"
VIProductVersion "{{version}}.0"
VIAddVersionKey "ProductName" "Analytify"
VIAddVersionKey "CompanyName" "{{publisher}}"
VIAddVersionKey "FileDescription" "Analytify Setup"
VIAddVersionKey "FileVersion" "{{version}}"
VIAddVersionKey "ProductVersion" "{{version}}"
VIAddVersionKey "LegalCopyright" "{{publisher}}"

!define MUI_ICON "{{installer_icon}}"
!define MUI_UNICON "{{installer_icon}}"
!define MUI_FINISHPAGE_RUN "$INSTDIR\Analytify.exe"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
; Windows chooses the language. The first one counts for all others.
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "German"
LangString OPEN ${LANG_ENGLISH} "Analytify is still open. Close it and try again."
LangString OPEN ${LANG_GERMAN} "Analytify ist noch offen. Schließe es und versuche es noch einmal."

; Windows does not let go of a program that runs.
!macro RemoveProgram
  retry:
  ClearErrors
  Delete "$INSTDIR\Analytify.exe"
  IfErrors 0 removed
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(OPEN)" /SD IDCANCEL IDRETRY retry
  SetErrorLevel 2
  Quit
  removed:
  RMDir /r "$INSTDIR\assets"
!macroend

Section
  !insertmacro RemoveProgram
  SetOutPath "$INSTDIR"
  File "/oname=Analytify.exe" "{{main_binary_path}}"
  {{#each staged_files}}
  SetOutPath "$INSTDIR\{{this.target_dir}}"
  File "{{this.source}}"
  {{/each}}
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Analytify.lnk" "$INSTDIR\Analytify.exe"

  WriteRegStr HKCU "${ENTRY}" "DisplayName" "Analytify"
  WriteRegStr HKCU "${ENTRY}" "DisplayIcon" "$INSTDIR\Analytify.exe"
  WriteRegStr HKCU "${ENTRY}" "DisplayVersion" "{{version}}"
  WriteRegStr HKCU "${ENTRY}" "Publisher" "{{publisher}}"
  WriteRegStr HKCU "${ENTRY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ENTRY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${ENTRY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${ENTRY}" "NoModify" 1
  WriteRegDWORD HKCU "${ENTRY}" "NoRepair" 1
SectionEnd

; Settings and saved lists are in another folder and stay.
Section "Uninstall"
  !insertmacro RemoveProgram
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Analytify.lnk"
  DeleteRegKey HKCU "${ENTRY}"
SectionEnd
