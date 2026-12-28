!macro NSIS_HOOK_POSTINSTALL
  ; Persist the language chosen during installation so ScreenLAN launches in that language
  StrCpy $0 "en"
  IntCmp $LANGUAGE 1036 0 +2 +2
  StrCpy $0 "fr"
  IntCmp $LANGUAGE 1034 0 +2 +2
  StrCpy $0 "es"
  IntCmp $LANGUAGE 1031 0 +2 +2
  StrCpy $0 "de"
  FileOpen $1 "$INSTDIR\lang.txt" w
  FileWrite $1 $0
  FileClose $1
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$INSTDIR\lang.txt"
  Delete "$INSTDIR\screenlan-sender.exe.old"
  Delete "$INSTDIR\screenlan-sender.exe.update.tmp"
!macroend
