Unicode true
RequestExecutionLevel user
SetCompressor /SOLID lzma
ManifestDPIAware true
!include MUI2.nsh
!include x64.nsh
!include WinVer.nsh

Name "LaxSearch"
OutFile "..\dist\LaxSearch-Setup-0.2.0-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\LaxSearch"
BrandingText "LaxSearch  /  0.2.0"
VIProductVersion "0.2.0.0"
VIAddVersionKey "ProductName" "LaxSearch"
VIAddVersionKey "FileDescription" "LaxSearch Setup"
VIAddVersionKey "FileVersion" "0.2.0"
VIAddVersionKey "LegalCopyright" "LaxSearch contributors"
!define MUI_ICON "lax.ico"
!define MUI_UNICON "lax.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "welcome.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "welcome.bmp"
!define MUI_BGCOLOR "F5FBFB"
!define MUI_TEXTCOLOR "132935"
!define MUI_WELCOMEPAGE_TITLE "Ваш браузер LaxSearch"
!define MUI_WELCOMEPAGE_TEXT "Настраивайте главную, меняйте цвета и добавляйте любимые сайты.$\r$\n$\r$\nУстановка только для вашей учётной записи Windows. Права администратора не нужны. Браузер по умолчанию не изменится.$\r$\n$\r$\nПапка установки:$\r$\n$INSTDIR"
!define MUI_FINISHPAGE_TITLE "LaxSearch установлен"
!define MUI_FINISHPAGE_TEXT "Начните с кнопки «Настроить» на главной. Для смены поисковой системы нажмите на её название в строке поиска.$\r$\n$\r$\nДля работы нужен актуальный Microsoft Edge WebView2 Runtime."
!define MUI_FINISHPAGE_RUN "$INSTDIR\LaxSearch.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Открыть LaxSearch"
!define MUI_COMPONENTSPAGE_NODESC
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH
!insertmacro MUI_LANGUAGE "Russian"

!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\LaxSearch"
!define WV "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "Требуется Windows x64."
    Abort
  ${EndIf}
  ${IfNot} ${AtLeastWin10}
    MessageBox MB_OK|MB_ICONSTOP "Требуется Windows 10 или 11."
    Abort
  ${EndIf}
  SetRegView 32
  ReadRegStr $0 HKLM "${WV}" "pv"
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    ReadRegStr $0 HKCU "${WV}" "pv"
  ${EndIf}
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    MessageBox MB_YESNO|MB_ICONQUESTION "WebView2 Runtime не найден. Открыть официальный сайт Microsoft для установки Evergreen Runtime? После установки WebView2 запустите этот мастер заново." /SD IDNO IDNO no
    ExecShell "open" "https://developer.microsoft.com/microsoft-edge/webview2/#download-section"
    no:
    Abort
  ${EndIf}
FunctionEnd

Section "LaxSearch и ярлык в меню «Пуск»" SEC_APP
  SectionIn RO
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "..\dist\app\LaxSearch.exe"
  !if /FileExists "..\dist\app\WebView2Loader.dll"
     File "..\dist\app\WebView2Loader.dll"
  !endif
  File "..\dist\app\README.txt"
  File "..\dist\app\THIRD-PARTY.txt"
  File "..\dist\app\LICENSE.txt"
  SetOutPath "$INSTDIR\ui"
  File "..\dist\app\ui\*.*"
  SetOutPath "$INSTDIR\example"
  File "..\dist\app\example\*.*"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\LaxSearch.lnk" "$INSTDIR\LaxSearch.exe"
  SetRegView 64
  WriteRegStr HKCU "${ARP}" "DisplayName" "LaxSearch"
  WriteRegStr HKCU "${ARP}" "DisplayVersion" "0.2.0"
  WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\LaxSearch.exe"
  WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ARP}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${ARP}" "NoModify" 1
  WriteRegDWORD HKCU "${ARP}" "NoRepair" 1
SectionEnd

Section /o "Ярлык на рабочем столе"
  CreateShortcut "$DESKTOP\LaxSearch.lnk" "$INSTDIR\LaxSearch.exe"
  WriteRegDWORD HKCU "${ARP}" "DesktopLink" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  SetRegView 64
  ReadRegDWORD $0 HKCU "${ARP}" "DesktopLink"
  ${If} $0 == 1
    Delete "$DESKTOP\LaxSearch.lnk"
  ${EndIf}
  Delete "$SMPROGRAMS\LaxSearch.lnk"
  Delete "$INSTDIR\ui\index.html"
  Delete "$INSTDIR\ui\app.js"
  Delete "$INSTDIR\ui\library.js"
  Delete "$INSTDIR\ui\alpine.webp"
  Delete "$INSTDIR\ui\style.css"
  Delete "$INSTDIR\ui\mark.svg"
  Delete "$INSTDIR\ui\fjord.svg"
  Delete "$INSTDIR\ui\amber.svg"
  Delete "$INSTDIR\ui\iris.svg"
  Delete "$INSTDIR\ui\mist.svg"
  Delete "$INSTDIR\ui\amber-sm.webp"
  Delete "$INSTDIR\ui\mist-sm.webp"
  Delete "$INSTDIR\ui\fjord-sm.webp"
  Delete "$INSTDIR\ui\iris-sm.webp"
  Delete "$INSTDIR\ui\alpine-sm.webp"
  RMDir "$INSTDIR\ui"
  Delete "$INSTDIR\example\manifest.json"
  Delete "$INSTDIR\example\reading.css"
  RMDir "$INSTDIR\example"
  Delete "$INSTDIR\LaxSearch.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\THIRD-PARTY.txt"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${ARP}"
SectionEnd
