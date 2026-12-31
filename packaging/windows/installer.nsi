; Built by packaging/build-windows.sh
Unicode true
!include "MUI2.nsh"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Newshound"
Name "Nana's Puzzle Search"
OutFile "${OUT}"
InstallDir "$PROGRAMFILES64\Newshound"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
BrandingText "Nana's Puzzle Search ${VERSION}"
!define MUI_ICON "..\icons\newshound.ico"
!define MUI_UNICON "..\icons\newshound.ico"
!define MUI_FINISHPAGE_RUN "$WINDIR\explorer.exe"
!define MUI_FINISHPAGE_RUN_PARAMETERS '$\"$INSTDIR\newshound.exe$\"'
!define MUI_FINISHPAGE_RUN_TEXT "Read all about it: play now"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Nana's Puzzle Search"
VIAddVersionKey "FileDescription" "Nana's Puzzle Search setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "techytj"

Function .onInit
  SetRegView 64
  SetShellVarContext all
FunctionEnd
Function un.onInit
  SetRegView 64
  SetShellVarContext all
FunctionEnd

Section "Install"
  nsExec::Exec 'taskkill /im newshound.exe /f'
  SetOutPath "$INSTDIR\fonts"
  File "..\..\assets\OFL-*.txt"
  SetOutPath "$INSTDIR\softgl"
  File "${SOFTGL}\opengl32.dll"
  File "${SOFTGL}\libgallium_wgl.dll"
  File "/oname=newshound.exe" "${BIN}"
  SetOutPath "$INSTDIR"
  File "/oname=newshound.exe" "${BIN}"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  ; (the name it had before version 0.4)
  Delete "$SMPROGRAMS\Newshound.lnk"
  Delete "$DESKTOP\Newshound.lnk"
  CreateShortcut "$SMPROGRAMS\Nana's Puzzle Search.lnk" "$INSTDIR\newshound.exe"
  CreateShortcut "$DESKTOP\Nana's Puzzle Search.lnk" "$INSTDIR\newshound.exe"
  WriteRegStr HKLM "${KEY}" "DisplayName" "Nana's Puzzle Search"
  WriteRegStr HKLM "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "${KEY}" "DisplayIcon" "$INSTDIR\newshound.exe"
  WriteRegStr HKLM "${KEY}" "Publisher" "techytj"
  WriteRegStr HKLM "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKLM "${KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKLM "${KEY}" "NoModify" 1
  WriteRegDWORD HKLM "${KEY}" "NoRepair" 1
SectionEnd

; (saved games in %APPDATA%\newshound are kept on purpose)
Section "Uninstall"
  nsExec::Exec 'taskkill /im newshound.exe /f'
  Delete "$SMPROGRAMS\Nana's Puzzle Search.lnk"
  Delete "$DESKTOP\Nana's Puzzle Search.lnk"
  RMDir /r "$INSTDIR\softgl"
  RMDir /r "$INSTDIR\fonts"
  Delete "$INSTDIR\newshound.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKLM "${KEY}"
SectionEnd
