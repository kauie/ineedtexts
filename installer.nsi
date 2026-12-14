Unicode True
!include MUI2.nsh
!include x64.nsh
!include FileFunc.nsh
!define PRODUCT "ineedtexts"
!define REGKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\ineedtexts"
!define APP "..\ineedtexts"
Name "${PRODUCT}"
OutFile "..\ineedtexts-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\ineedtexts"
InstallDirRegKey HKCU "${REGKEY}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 32
ManifestDPIAware true
Icon "ineedtexts.ico"
UninstallIcon "ineedtexts.ico"
VIProductVersion "1.0.0.0"
VIAddVersionKey "ProductName" "ineedtexts"
VIAddVersionKey "CompanyName" "kauie"
VIAddVersionKey "FileDescription" "ineedtexts offline English transcription"
VIAddVersionKey "FileVersion" "1.0.0"
VIAddVersionKey "LegalCopyright" "Copyright 2026 kauie"
!define MUI_ICON "ineedtexts.ico"
!define MUI_UNICON "ineedtexts.ico"
!define MUI_WELCOMEPAGE_TITLE "Set up ineedtexts"
!define MUI_WELCOMEPAGE_TEXT "Transcribe English on this PC. Low-end and Balanced work offline immediately. Download Ultra later in Settings.$\r$\n$\r$\nClose ineedtexts before updating. To keep a portable installation's history and Ultra model, choose its existing folder."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\ineedtexts.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Var portable
Function .onInit
  SetShellVarContext current
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "ineedtexts requires 64-bit Windows."
    Abort
  ${EndIf}
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/PORTABLE" $1
  IfErrors +2
    StrCpy $portable "1"
FunctionEnd
Section "ineedtexts with offline English" Main
  SectionIn RO
  SetOutPath "$INSTDIR"
  SetOverwrite on
  File "${APP}\ineedtexts.exe"
  File "${APP}\sherpa-onnx-c-api.dll"
  File "${APP}\onnxruntime.dll"
  File "${APP}\onnxruntime_providers_shared.dll"
  File "${APP}\LICENSE"
  File "${APP}\README.md"
  SetOutPath "$INSTDIR\english"
  File "${APP}\english\*.onnx"
  File "${APP}\english\tokens.txt"
  SetOutPath "$INSTDIR\licenses"
  File "${APP}\licenses\*"
  SetOutPath "$INSTDIR"
  StrCmp $portable "1" finished
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${REGKEY}" "DisplayName" "ineedtexts"
  WriteRegStr HKCU "${REGKEY}" "DisplayVersion" "1.0.0"
  WriteRegStr HKCU "${REGKEY}" "Publisher" "kauie"
  WriteRegStr HKCU "${REGKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${REGKEY}" "DisplayIcon" "$INSTDIR\ineedtexts.exe"
  WriteRegStr HKCU "${REGKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  CreateShortCut "$SMPROGRAMS\ineedtexts.lnk" "$INSTDIR\ineedtexts.exe"
  finished:
SectionEnd
Section /o "Desktop shortcut" Desktop
  StrCmp $portable "1" +2
    CreateShortCut "$DESKTOP\ineedtexts.lnk" "$INSTDIR\ineedtexts.exe"
SectionEnd
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${Main} "Includes the local speech model and a Start menu shortcut."
  !insertmacro MUI_DESCRIPTION_TEXT ${Desktop} "Add a shortcut to your desktop."
!insertmacro MUI_FUNCTION_DESCRIPTION_END
Section "Uninstall"
  SetShellVarContext current
  Delete "$INSTDIR\ineedtexts.exe"
  Delete "$INSTDIR\sherpa-onnx-c-api.dll"
  Delete "$INSTDIR\onnxruntime.dll"
  Delete "$INSTDIR\onnxruntime_providers_shared.dll"
  Delete "$INSTDIR\english\encoder.int8.onnx"
  Delete "$INSTDIR\english\decoder.int8.onnx"
  Delete "$INSTDIR\english\joiner.int8.onnx"
  Delete "$INSTDIR\english\tokens.txt"
  RMDir "$INSTDIR\english"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\Uninstall.exe"
  Delete "$SMPROGRAMS\ineedtexts.lnk"
  Delete "$DESKTOP\ineedtexts.lnk"
  DeleteRegKey HKCU "${REGKEY}"
  RMDir "$INSTDIR"
SectionEnd
