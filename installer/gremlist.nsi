Unicode true
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "StrFunc.nsh"
${UnStrStr}

!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Gremlist"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"

Name "Gremlist"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\Gremlist"
BrandingText "Gremlist ${VERSION}"
ShowInstDetails nevershow
ShowUninstDetails nevershow

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Gremlist"
VIAddVersionKey "FileDescription" "Gremlist installer"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT licence"

!define MUI_ICON "..\art\installer\icon.ico"
!define MUI_UNICON "..\art\installer\icon.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "..\art\installer\side.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP_STRETCH AspectFitHeight
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "..\art\installer\side.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP_STRETCH AspectFitHeight

!define MUI_WELCOMEPAGE_TITLE "Install Gremlist"
!define MUI_WELCOMEPAGE_TEXT "Sticky notes and one list of everything you have to do.$\r$\n$\r$\nIf Gremlist is already on this PC, this updates it. Your notes stay as they are.$\r$\n$\r$\nGremlist closes for a moment if it is open."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TITLE "Gremlist is ready"
!define MUI_FINISHPAGE_TEXT "You can find it in the Start menu."
!define MUI_FINISHPAGE_RUN "$INSTDIR\gremlist.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Open Gremlist"
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Put a shortcut on the desktop"
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION DesktopShortcut
!define MUI_FINISHPAGE_NOREBOOTSUPPORT
!insertmacro MUI_PAGE_FINISH

!define MUI_UNCONFIRMPAGE_TEXT_TOP "This removes the program. Your notes stay on this PC, so they are there if you install Gremlist again."
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!define MUI_FINISHPAGE_TITLE "Gremlist is removed"
!define MUI_FINISHPAGE_TEXT "Your notes are still in this folder:$\r$\n$APPDATA\Gremlist$\r$\n$\r$\nDelete that folder if you do not want them any more."
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "English"

!macro CloseGremlist PROGRAM
  ExecWait '"${PROGRAM}" --quit' $0
  ${If} $0 <> 0
    MessageBox MB_OK|MB_ICONEXCLAMATION "Gremlist is still open. Press Quit in its Settings, then try again." /SD IDOK
    Abort
  ${EndIf}
!macroend

Section
  InitPluginsDir
  SetOutPath $PLUGINSDIR
  File "${EXE}"
  !insertmacro CloseGremlist "$PLUGINSDIR\gremlist.exe"

  SetOutPath $INSTDIR
  File "${EXE}"
  File "..\LICENSE"
  SetOutPath "$INSTDIR\font-licences"
  File "..\assets\fonts\licences\*"
  SetOutPath $INSTDIR
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Gremlist.lnk" "$INSTDIR\gremlist.exe"

  ReadRegStr $1 HKCU "${RUN}" "Gremlist"
  ${If} $1 != ""
    WriteRegStr HKCU "${RUN}" "Gremlist" '"$INSTDIR\gremlist.exe" --quiet'
  ${EndIf}

  WriteRegStr HKCU "${KEY}" "DisplayName" "Gremlist"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\gremlist.exe"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "Publisher" "JlordS32"
  WriteRegStr HKCU "${KEY}" "URLInfoAbout" "https://github.com/JlordS32/gremlist"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${KEY}" "EstimatedSize" $0
SectionEnd

Function DesktopShortcut
  CreateShortcut "$DESKTOP\Gremlist.lnk" "$INSTDIR\gremlist.exe"
FunctionEnd

Section "Uninstall"
  !insertmacro CloseGremlist "$INSTDIR\gremlist.exe"

  ReadRegStr $1 HKCU "${RUN}" "Gremlist"
  ${UnStrStr} $2 $1 "$INSTDIR\gremlist.exe"
  ${If} $2 != ""
    DeleteRegValue HKCU "${RUN}" "Gremlist"
  ${EndIf}

  Delete "$SMPROGRAMS\Gremlist.lnk"
  Delete "$DESKTOP\Gremlist.lnk"
  Delete "$INSTDIR\gremlist.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\font-licences\*"
  RMDir "$INSTDIR\font-licences"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${KEY}"
SectionEnd
