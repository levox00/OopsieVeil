Unicode true
RequestExecutionLevel user
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "Sections.nsh"
!define VERSION "0.1.0-preview.1"
!define APP "OopsieVeil"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\OopsieVeil"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define BUNDLE "..\target\preview-0.1.0"
!define PAYLOAD "${BUNDLE}\OopsieVeil"

Name "${APP} ${VERSION}"
OutFile "${BUNDLE}\OopsieVeil-${VERSION}-windows-x64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\OopsieVeil"
SetCompressor /SOLID lzma
Icon "${BUNDLE}\oopsieveil.ico"
UninstallIcon "${BUNDLE}\oopsieveil.ico"
VIProductVersion "0.1.0.1"
VIAddVersionKey "ProductName" "OopsieVeil"
VIAddVersionKey "FileDescription" "OopsieVeil Preview Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "OopsieVeil contributors"

!define MUI_ABORTWARNING
!define MUI_COMPONENTSPAGE_TEXT_TOP "Install OopsieVeil for this Windows account. Choose whether to open it at sign-in. Sources always start disconnected."
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TEXT "Open OopsieVeil from Start. With the DLL loaded, closing the window can keep the app running without a tray icon. Use Settings > Quit app before updating or uninstalling."
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "OopsieVeil for Windows x64" Core
    SectionIn RO
    SetShellVarContext current
    SetOutPath "$INSTDIR"
    File "${PAYLOAD}\oopsieveil.exe"
    File "${PAYLOAD}\veil_runtime.dll"
    File "${PAYLOAD}\veil-dummy.exe"
    File "${PAYLOAD}\Notepad.txt"
    File "${PAYLOAD}\Quickstart.txt"
    File "${PAYLOAD}\ThirdPartyNotices.txt"
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    CreateShortcut "$SMPROGRAMS\OopsieVeil.lnk" "$INSTDIR\oopsieveil.exe"
    WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "OopsieVeil Preview"
    WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\oopsieveil.exe"
    WriteRegStr HKCU "${UNINSTALL}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
    WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
SectionEnd

Section "Start OopsieVeil with Windows" Startup
    WriteRegStr HKCU "${RUN}" "OopsieVeil" '"$INSTDIR\oopsieveil.exe" --startup'
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
    !insertmacro MUI_DESCRIPTION_TEXT ${Core} "App, shared runtime, test lab and sample data. Close OopsieVeil fully before upgrading."
    !insertmacro MUI_DESCRIPTION_TEXT ${Startup} "Open OopsieVeil at sign-in. You can turn this off or choose Start minimized in Settings."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Function .onInit
    IfSilent 0 +2
        Abort
    StrCpy $INSTDIR "$LOCALAPPDATA\Programs\OopsieVeil"
    ReadRegStr $0 HKCU "${UNINSTALL}" "InstallLocation"
    ReadRegStr $1 HKCU "${RUN}" "OopsieVeil"
    ${If} $0 != ""
    ${AndIf} $1 == ""
        !insertmacro UnselectSection ${Startup}
    ${EndIf}
FunctionEnd

Function .onInstSuccess
    ${IfNot} ${SectionIsSelected} ${Startup}
        ReadRegStr $0 HKCU "${RUN}" "OopsieVeil"
        ${If} $0 == '"$INSTDIR\oopsieveil.exe" --startup'
        ${OrIf} $0 == '$INSTDIR\oopsieveil.exe --startup'
            DeleteRegValue HKCU "${RUN}" "OopsieVeil"
        ${EndIf}
    ${EndIf}
FunctionEnd

Section "Uninstall"
    SetShellVarContext current
    ClearErrors
    Delete "$INSTDIR\oopsieveil.exe"
    IfErrors 0 +3
        MessageBox MB_OK|MB_ICONEXCLAMATION "Choose Settings > Quit app in OopsieVeil, close the Lab and retry."
        Abort
    ReadRegStr $0 HKCU "${RUN}" "OopsieVeil"
    ${If} $0 == '"$INSTDIR\oopsieveil.exe" --startup'
    ${OrIf} $0 == '$INSTDIR\oopsieveil.exe --startup'
        DeleteRegValue HKCU "${RUN}" "OopsieVeil"
    ${EndIf}
    Delete "$SMPROGRAMS\OopsieVeil.lnk"
    DeleteRegKey HKCU "${UNINSTALL}"
    Delete "$INSTDIR\veil-dummy.exe"
    Delete "$INSTDIR\veil_runtime.dll"
    Delete "$INSTDIR\Notepad.txt"
    Delete "$INSTDIR\Quickstart.txt"
    Delete "$INSTDIR\ThirdPartyNotices.txt"
    Delete "$INSTDIR\Uninstall.exe"
    RMDir "$INSTDIR"
SectionEnd
