; SPDX-License-Identifier: GPL-3.0-or-later
; Copyright (C) 2026 Mr-Aurevo-X
;
; The app is shown as "Hub Dev". Its internal name (PRODUCTNAME) stays LocalDock: the install
; folder and the uninstall key come from it, and changing it would install a second copy
; next to the existing one. Only what the user reads is renamed here.

!define DISPLAYED_NAME "Hub Dev"

; Renames the shortcut just written by the installer, and replaces the one of an earlier update.
!macro RENAME_SHORTCUT FOLDER
  ${If} ${FileExists} "${FOLDER}\${PRODUCTNAME}.lnk"
    Delete "${FOLDER}\${DISPLAYED_NAME}.lnk"
    Rename "${FOLDER}\${PRODUCTNAME}.lnk" "${FOLDER}\${DISPLAYED_NAME}.lnk"
  ${EndIf}
!macroend

!macro DELETE_SHORTCUT FOLDER
  !insertmacro IsShortcutTarget "${FOLDER}\${DISPLAYED_NAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
  Pop $0
  ${If} $0 = 1
    !insertmacro UnpinShortcut "${FOLDER}\${DISPLAYED_NAME}.lnk"
    Delete "${FOLDER}\${DISPLAYED_NAME}.lnk"
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREFINISHPAGE
  ; The "create a desktop shortcut" box of the last page.
  !undef MUI_FINISHPAGE_SHOWREADME_FUNCTION
  !define MUI_FINISHPAGE_SHOWREADME_FUNCTION CreateDisplayedDesktopShortcut
  Function CreateDisplayedDesktopShortcut
    Call CreateOrUpdateDesktopShortcut
    !insertmacro RENAME_SHORTCUT "$DESKTOP"
  FunctionEnd
!macroend

!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayName" "${DISPLAYED_NAME}"
  !insertmacro RENAME_SHORTCUT "$SMPROGRAMS"
  !insertmacro RENAME_SHORTCUT "$DESKTOP"
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    !insertmacro DELETE_SHORTCUT "$SMPROGRAMS"
    !insertmacro DELETE_SHORTCUT "$DESKTOP"
  ${EndIf}
!macroend
