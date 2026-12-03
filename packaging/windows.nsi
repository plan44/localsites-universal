Unicode true
!include "x64.nsh"
!include "WinVer.nsh"
Name "LocalSites"
Icon "../assets/app-icon.ico"
UninstallIcon "../assets/app-icon.ico"
OutFile "/artifacts/LocalSites-0.1.0-windows-x64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\LocalSites"
RequestExecutionLevel user
SetCompressor /SOLID lzma
Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
Function .onInit
  ${IfNot} ${AtLeastWin10}
    MessageBox MB_OK|MB_ICONSTOP "LocalSites requires Windows 10 or later (64-bit). Windows 7, 8 and 8.1 are not supported."
    Abort
  ${EndIf}
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "LocalSites requires Windows 10 or later (64-bit). 32-bit Windows is not supported."
    Abort
  ${EndIf}
FunctionEnd
Section "LocalSites"
  SetOutPath "$INSTDIR"
  File "/artifacts/windows-x86_64/localsites.exe"
  File "/artifacts/windows-x86_64/discovery-check.exe"
  File "/artifacts/windows-x86_64/README.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "$SMPROGRAMS\LocalSites"
  CreateShortcut "$SMPROGRAMS\LocalSites\LocalSites.lnk" "$INSTDIR\localsites.exe"
  CreateShortcut "$SMPROGRAMS\LocalSites\Uninstall.lnk" "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LocalSites" "DisplayName" "LocalSites"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LocalSites" "DisplayIcon" '"$INSTDIR\localsites.exe",0'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LocalSites" "DisplayVersion" "0.1.0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LocalSites" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LocalSites" "InstallLocation" "$INSTDIR"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LocalSites" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LocalSites" "NoRepair" 1
SectionEnd
Section "Uninstall"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LocalSites"
  Delete "$INSTDIR\localsites.exe"
  Delete "$INSTDIR\discovery-check.exe"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\LocalSites\LocalSites.lnk"
  Delete "$SMPROGRAMS\LocalSites\Uninstall.lnk"
  RMDir "$SMPROGRAMS\LocalSites"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LocalSites"
SectionEnd
