# P22 — Reference Corpus Cleanup Log

Executed 2026-12-22 per `OXIDE_UPGRADE_PLAN.md` phase P22. Scope: `reference/reference-pics/` + `reference/reference-docs/` only.

**Invariant honored:** no file deleted unless its hash matches another kept file (dedupe) or its content proved a wrong extension (normalize).

## 1. Wrong-extension normalization — 53 renames

Every raster file was magic-byte sniffed (PNG `89 50 4E 47`, GIF `47 49 46 38`, JPEG `FF D8 FF`, WEBP `RIFF....WEBP`, BMP `42 4D`) and renamed to the extension matching its content. Files named `X.<ext>.webp` whose content is `<ext>` were collapsed to `X.<ext>` (the `.webp` was a bogus scrape artifact). 0 files had `bmp` content.

| Old name | New name | Content |
|---|---|---|
| `-ZPCFpSi0HV7vMEiggHXlxlF3VJU7R8UzNA4hpo3xXI.jpg` | `-ZPCFpSi0HV7vMEiggHXlxlF3VJU7R8UzNA4hpo3xXI.gif` | gif |
| `3D-MID%20Design%20Guide%3A%20A%20Comprehensive%20Whitepaper-96992.jpg.webp` | `3D-MID%20Design%20Guide%3A%20A%20Comprehensive%20Whitepaper-96992.jpg.png` | png |
| `3D-MID%20in%20Focus%3A%20Principles%2C%20Processes%2C%20and%20Practical%20Use-97140.jpg.webp` | `3D-MID%20in%20Focus%3A%20Principles%2C%20Processes%2C%20and%20Practical%20Use-97140.jpg.png` | png |
| `A%20Schematic%20Tutorial%20in%20Altium%20Designer%3A%20The%20Journey%20of%20a%20Thousand%20PCBs-68725.jpg` | `A%20Schematic%20Tutorial%20in%20Altium%20Designer%3A%20The%20Journey%20of%20a%20Thousand%20PCBs-68725.gif` | gif |
| `AD25.PNG.webp` | `AD25.PNG` | png |
| `Altium%20Designer%20Quick-Start%20Tutorial%20Part%201-81759.jpg` | `Altium%20Designer%20Quick-Start%20Tutorial%20Part%201-81759.png` | png |
| `Altium%20Designer%3A%20The%20Best%20Circuit%20Design%20Software-80027.jpg` | `Altium%20Designer%3A%20The%20Best%20Circuit%20Design%20Software-80027.png` | png |
| `BOM%20Portal%20Webinar.png.webp` | `BOM%20Portal%20Webinar.png` | png |
| `Circuit%20Diagram%20Maker%3A%20Your%20Guide%20to%20Building%20with%20Altium%20Designer-76728.jpg.webp` | `Circuit%20Diagram%20Maker%3A%20Your%20Guide%20to%20Building%20with%20Altium%20Designer-76728.jpg.png` | png |
| `Decoupling%20Capacitor%20Connections%3A%20Traces%20or%20Vias%3F-99193.jpg` | `Decoupling%20Capacitor%20Connections%3A%20Traces%20or%20Vias%3F-99193.png` | png |
| `ECAD%20Is%20IMSE%20Ready%3A%20Adapting%20Design%20Tools%20for%20Printed%20Electronics-96710.jpg.webp` | `ECAD%20Is%20IMSE%20Ready%3A%20Adapting%20Design%20Tools%20for%20Printed%20Electronics-96710.jpg` | jpg |
| `Electronic%20Component%20Traceability.jpg.webp` | `Electronic%20Component%20Traceability.jpg` | jpg |
| `Getting%20Started%20for%20PCB%20Design%20Engineers-99028.jpg` | `Getting%20Started%20for%20PCB%20Design%20Engineers-99028.png` | png |
| `Harness%20design%20demo.PNG.webp` | `Harness%20design%20demo.PNG` | png |
| `How%20Do%20Ferrite%20Beads%20Work%20and%20How%20Do%20You%20Choose%20the%20Right%20One%3F-85798.jpg` | `How%20Do%20Ferrite%20Beads%20Work%20and%20How%20Do%20You%20Choose%20the%20Right%20One%3F-85798.gif` | gif |
| `How%20Do%20PCB%20Designers%20Choose%20Components%3F-98856.jpg` | `How%20Do%20PCB%20Designers%20Choose%20Components%3F-98856.png` | png |
| `How%20to%20Make%20Your%20Analog%20Filter%20Tunable-100920.jpg.webp` | `How%20to%20Make%20Your%20Analog%20Filter%20Tunable-100920.jpg.png` | png |
| `How%20to%20Place%20PCB%20Cavities%20for%20Embedded%20SMD%20Parts-91174.jpg` | `How%20to%20Place%20PCB%20Cavities%20for%20Embedded%20SMD%20Parts-91174.png` | png |
| `How%20to%20Use%20AC%20Coupling%20Capacitors%20in%20High-Speed%20PCBs-97660.jpg.webp` | `How%20to%20Use%20AC%20Coupling%20Capacitors%20in%20High-Speed%20PCBs-97660.jpg` | jpg |
| `Injection%20Molded%20Structural%20Electronics%3A%20Creating%20Smart%20Surfaces%20with%20Electronic%20Functionality-52815.jpg.webp` | `Injection%20Molded%20Structural%20Electronics%3A%20Creating%20Smart%20Surfaces%20with%20Electronic%20Functionality-52815.jpg` | jpg |
| `Interactive%20Commenting%20in%20Altium%20365-77014.jpg.webp` | `Interactive%20Commenting%20in%20Altium%20365-77014.jpg` | jpg |
| `JG4XddSFxL70a4XCMo53KjPGKHJoUmjVG_rlqqU8GYw.jpg` | `JG4XddSFxL70a4XCMo53KjPGKHJoUmjVG_rlqqU8GYw.gif` | gif |
| `KGzGmuj9DqXcYz7sR0mFZYsZh0ofGtBYTD4z6bNlqv8.jpg` | `KGzGmuj9DqXcYz7sR0mFZYsZh0ofGtBYTD4z6bNlqv8.gif` | gif |
| `LMlEVBL8Jghuc1I2ExpYqECuXlnv-DgCAnpibsMt2Mc.jpg` | `LMlEVBL8Jghuc1I2ExpYqECuXlnv-DgCAnpibsMt2Mc.gif` | gif |
| `Lenght%20tuning.PNG.webp` | `Lenght%20tuning.PNG` | png |
| `Let%20GreenPAK%20Replace%20Your%20Buck%20and%20Boost%20Converters-100951.jpg.webp` | `Let%20GreenPAK%20Replace%20Your%20Buck%20and%20Boost%20Converters-100951.jpg.png` | png |
| `Level%20Up%20Your%20Design%20Skills%20-%20Altium%20Designer%20Getting%20Started%20User%20Guide-68136.jpg.webp` | `Level%20Up%20Your%20Design%20Skills%20-%20Altium%20Designer%20Getting%20Started%20User%20Guide-68136-1.jpg` ⚠ collision | jpg |
| `Multi-Board%20PCB%20Signal%20Integrity%3A%20A%20Complete%20Guide-96152.jpg.webp` | `Multi-Board%20PCB%20Signal%20Integrity%3A%20A%20Complete%20Guide-96152.jpg` | jpg |
| `New%20Snapping%20Options-49341.jpg.webp` | `New%20Snapping%20Options-49341.jpg` | jpg |
| `PCB%20Design%20Guidelines%20for%20Using%20TVS%20Diode%20for%20Transient%20Protection-97603.jpg.webp` | `PCB%20Design%20Guidelines%20for%20Using%20TVS%20Diode%20for%20Transient%20Protection-97603.jpg` | jpg |
| `PCB%20Layout%20Replication-96990.jpg` | `PCB%20Layout%20Replication-96990.png` | png |
| `Precision%20Current%20Source%20and%20Sink%20in%20Mixed-Signal%20ASICs-100315.jpg.webp` | `Precision%20Current%20Source%20and%20Sink%20in%20Mixed-Signal%20ASICs-100315.jpg.png` | png |
| `Properties%20Panel%20Tuning-81217.jpg.webp` | `Properties%20Panel%20Tuning-81217.jpg.png` | png |
| `Properties%20panel%20document%20options%20in%20SCH%20editors-82174.jpg.webp` | `Properties%20panel%20document%20options%20in%20SCH%20editors-82174.jpg.png` | png |
| `Relative%20tuning-81222.jpg.webp` | `Relative%20tuning-81222.jpg.png` | png |
| `Standards%20for%20PCB%20Thermal%20Shock%20Testing-77080.jpg` | `Standards%20for%20PCB%20Thermal%20Shock%20Testing-77080.png` | png |
| `The%20Right%20Way%20to%20Define%20PCB%20Trace%20Width-99617.jpg.webp` | `The%20Right%20Way%20to%20Define%20PCB%20Trace%20Width-99617.jpg.png` | png |
| `View%20Configuration%20Panel-85901.jpg` | `View%20Configuration%20Panel-85901.png` | png |
| `What%20Are%20Netlists%20in%20PCB%20Design%20Projects%3F-83959.jpg` | `What%20Are%20Netlists%20in%20PCB%20Design%20Projects%3F-83959.png` | png |
| `What%20is%20GreenPAK%3F-100303.jpg.webp` | `What%20is%20GreenPAK%3F-100303.jpg.png` | png |
| `What%26%23039%3Bs%20New%3A%20Altium%20365-77938.jpg.webp` | `What%26%23039%3Bs%20New%3A%20Altium%20365-77938.jpg` | jpg |
| `What%E2%80%99s%20New%20in%20Altium%20365%3A%20Compare%20Bills%20of%20Material%20%28BOM%29%2C%20Add%20Comments%20to%20the%20BOM%2C%20Create%20and%20Manage%20Project%20History%20Tags%2C%20PCB%20Design%20Review%20Competition%20Winners-82459.jpg.webp` | `What%E2%80%99s%20New%20in%20Altium%20365%3A%20Compare%20Bills%20of%20Material%20%28BOM%29%2C%20Add%20Comments%20to%20the%20BOM%2C%20Create%20and%20Manage%20Project%20History%20Tags%2C%20PCB%20Design%20Review%20Competition%20Winners-82459.jpg.png` | png |
| `What%E2%80%99s%20New%20in%20Altium%20365%3A%20Library%20Health%20Dashboard%2C%20BOM%20Viewer%2C%20and%20Conflict%20Prevention-80171.jpg.webp` | `What%E2%80%99s%20New%20in%20Altium%20365%3A%20Library%20Health%20Dashboard%2C%20BOM%20Viewer%2C%20and%20Conflict%20Prevention-80171.jpg.png` | png |
| `What%E2%80%99s%20New%20in%20Altium%20365%3A%20The%20New%20Library%20Importer%2C%20Generic%20Components%2C%20and%20MCAD%20CoDesigner%203.0%20with%20Support%20for%20Multi-board%20Assemblies-81069.jpg.webp` | `What%E2%80%99s%20New%20in%20Altium%20365%3A%20The%20New%20Library%20Importer%2C%20Generic%20Components%2C%20and%20MCAD%20CoDesigner%203.0%20with%20Support%20for%20Multi-board%20Assemblies-81069.jpg.png` | png |
| `What%E2%80%99s%20New%20in%20Altium%20365%3A%20Version%20Control%20for%20Hardware%2C%20Layer%20Stackup%20in%20Web%20Viewer%2C%20and%20SOC%202%20Type%201%20Certification-79436.jpg.webp` | `What%E2%80%99s%20New%20in%20Altium%20365%3A%20Version%20Control%20for%20Hardware%2C%20Layer%20Stackup%20in%20Web%20Viewer%2C%20and%20SOC%202%20Type%201%20Certification-79436.jpg` | jpg |
| `Wire%20Bonding-96994.jpg.webp` | `Wire%20Bonding-96994.jpg.png` | png |
| `XQTP-UOrjmAVKkjgs3HdWOrm2CA4B21LGg-qTqktIyE.jpg` | `XQTP-UOrjmAVKkjgs3HdWOrm2CA4B21LGg-qTqktIyE.gif` | gif |
| `You%20Design%20%26amp%3B%20You%20Manufacture%3A%20Additive%20Manufacturing%20of%20Complex%20Multilayer%20Circuits-52825.jpg.webp` | `You%20Design%20%26amp%3B%20You%20Manufacture%3A%20Additive%20Manufacturing%20of%20Complex%20Multilayer%20Circuits-52825.jpg` | jpg |
| `Z2Data%20Webinar%20Cover.png.webp` | `Z2Data%20Webinar%20Cover.png` | png |
| `pvqdeZ1XffgzhE3SCiIvWOSNrcLk6oA6KwyGl6-17nY.jpg` | `pvqdeZ1XffgzhE3SCiIvWOSNrcLk6oA6KwyGl6-17nY.gif` | gif |
| `routing.PNG.webp` | `routing.PNG` | png |
| `wtfyDotRM5qN5srwx6trwZbsqFUPFCnFGUjj4LSZnDU.jpg` | `wtfyDotRM5qN5srwx6trwZbsqFUPFCnFGUjj4LSZnDU.gif` | gif |
| `zyPKv3GyJWGRe_0EEZy4BPeqBASw2ACH6gI3viVaFDY.jpg` | `zyPKv3GyJWGRe_0EEZy4BPeqBASw2ACH6gI3viVaFDY.gif` | gif |

**Collision resolved:** `Level%20Up%20Your%20Design%20Skills%20-%20Altium%20Designer%20Getting%20Started%20User%20Guide-68136.jpg.webp` → content is `jpg` but `Level%20Up%20Your%20Design%20Skills%20-%20Altium%20Designer%20Getting%20Started%20User%20Guide-68136.jpg` already existed (different content), so it was renamed to `Level%20Up%20Your%20Design%20Skills%20-%20Altium%20Designer%20Getting%20Started%20User%20Guide-68136-1.jpg`.

## 2. Duplicates — 109 files removed in 83 hash groups

All 6,817 files were `sha256`-summed **after** the renames. 83 hash groups held >1 file (192 files total). Per group the keeper is: (1) the file whose extension already matched its content, then (2) the shortest path, then (3) alphabetical. Every deleted file below lists its kept twin, so each deleted file's hash matches a kept file.

| Removed | Kept (same sha256) | sha256 (first 12) |
|---|---|---|
| `AD-But_AddSoltion.webp` | `AD-But_Add.webp` | `7190ac53a218` |
| `PlaceButton_AD21.webp` | `AD-But_Place.webp` | `37b067ca2da6` |
| `AN-But_TasklistRefresh.webp` | `AN-But_Refresh.webp` | `90747388981a` |
| `design-environment__ActiveWorkspaceControl_Connected_AD23.webp` | `ActiveWS_Connected_AD22.webp` | `e8bd21428add` |
| `design-environment__ActiveWorkspaceControl_NotConnected_AD23.webp` | `ActiveWS_NotConnected_AD22.webp` | `2dd52d4b07b7` |
| `PartChoices_AddButton_19_0.webp` | `BCE_AddButton_19_0.webp` | `b8a83286c43d` |
| `ComponentTypeDialog-PreferencesAccessButton.webp` | `BCE_ComponentType-PreferencesButton_19_0.webp` | `4a59edda3e4a` |
| `Btn_Features_AD23.webp` | `Btn_Features.webp` | `83b382101ea4` |
| `PCB_Component_Primitives_Strings_Locked.webp` | `Btn_PCBComponent_Primitives_Locked.webp` | `aeb23ffaf9c6` |
| `pcb-drawing__Tutorial_Btn_Panels_AD24.webp` | `Btn_Panels_AD24.webp` | `21f78230c932` |
| `capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `Btn_Panels_AD24.webp` | `21f78230c932` |
| `searching-acquiring-components__Tutorial_Btn_Panels_AD24.webp` | `Btn_Panels_AD24.webp` | `21f78230c932` |
| `creating-configuring-pcb-document__Tutorial_Btn_Panels_AD24.webp` | `Btn_Panels_AD24.webp` | `21f78230c932` |
| `creating-project-schematic-document__Tutorial_Btn_Panels_AD24.webp` | `Btn_Panels_AD24.webp` | `21f78230c932` |
| `pcb__Btn_Pause-NoBG.webp` | `Btn_Pause-NoBG.webp` | `6a8a9cb8a419` |
| `schematic__Btn_Pause-NoBG.webp` | `Btn_Pause-NoBG.webp` | `6a8a9cb8a419` |
| `design-environment__Btn_Pause-NoBG.webp` | `Btn_Pause-NoBG.webp` | `6a8a9cb8a419` |
| `pcb__Btn_Preferences_AD23.webp` | `Btn_Preferences_AD23.webp` | `fd990d50146d` |
| `schematic__Btn_Preferences_AD23.webp` | `Btn_Preferences_AD23.webp` | `fd990d50146d` |
| `design-environment__Btn_Preferences_AD23.webp` | `Btn_Preferences_AD23.webp` | `fd990d50146d` |
| `Btn_ViaUnlocked_AD22.webp` | `Unlock_Icon_AD21.webp` | `233098eb9ebc` |
| `CAM_Mischellaneous_AD_20_1.webp` | `preferences_misc_ad_20_1.webp` | `5c9a34a76dbe` |
| `ProjectOptions-ClassGeneration.webp` | `ClassGeneration_Rooms.webp` | `f040d96869c3` |
| `Collapse_Condition.webp` | `Contract.webp` | `10d6563d1ca7` |
| `Connection_Matrix_19.webp` | `Connection_Matrix.webp` | `58acf76c4bfe` |
| `schematic__Connectivity_Flat.webp` | `Connectivity_Flat.webp` | `488b1e49b65e` |
| `schematic__Connectivity_Hierarchical.webp` | `Connectivity_Hierarchical.webp` | `56353d754c63` |
| `ConstaintManager_Search_Remove_AD24_1.webp` | `Dlg_OpenProject_RemoveSearch_AD24_1.webp` | `2a0d53fc14a6` |
| `ContentCart-DeliverCartButton.webp` | `DeliverCartButton.webp` | `4d90ee6e8ca1` |
| `ContentCart-EditButton.webp` | `EditButton.webp` | `edab3c4155a5` |
| `ContentCart-PrepareCartButton.webp` | `PrepareCartButton.webp` | `ac9847e59d96` |
| `tutorial__Tutorial_CurrentUserControl_Licenses_AD24.webp` | `CurrentUserControl_Licenses_AD24.webp` | `9f53247fbbdb` |
| `tutorial__Tutorial_CurrentUserControl_NotSignedIn_AD24.webp` | `CurrentUserControl_NotSignedIn_AD24.webp` | `18bfbe224fa6` |
| `DbLink_DataLinkPropertiesDlg_AD18_1.webp` | `DataLinkPropertiesDlg_AD18_1.webp` | `9e22104385d3` |
| `Definition_EditStateControl_19_0.webp` | `EditControl_19_0.webp` | `677fa2454b5b` |
| `Delete_Condition.webp` | `Red_X_DarkGray.webp` | `3aab2c6375e2` |
| `Details.webp` | `info.webp` | `9fe0564feb7b` |
| `Pnl_Properties_MBS_Module_Entries_Btn_Remove.webp` | `Dlg_CreateProject_Parameters_Btn_Remove_AD24.webp` | `40431d2a4fe6` |
| `MB_Pnl_Properties_CustomPart_LinkedComponents_Remove_AD24_5.webp` | `Dlg_CreateProject_Parameters_Btn_Remove_AD24.webp` | `40431d2a4fe6` |
| `PartSync_Pnl_Properties_ParameterPapping_Btn_Remove_AD26_10.webp` | `Dlg_CreateProject_Parameters_Btn_Remove_AD24.webp` | `40431d2a4fe6` |
| `Harness_WD_Dlg_ECO_Btn_ExecuteChanges_AD25.webp` | `Dlg_ECO_Btn_ExecuteChanges.webp` | `796945d6d65b` |
| `creating-configuring-pcb-document__Tutorial_Dlg_ECO_Btn_ExecuteChanges_AD24.webp` | `Dlg_ECO_Btn_ExecuteChanges.webp` | `796945d6d65b` |
| `creating-configuring-pcb-document__Tutorial_Dlg_ECO_Btn_ValidateChanges_AD24.webp` | `Dlg_ECO_Btn_ValidateChanges.webp` | `ed115d4bfdc2` |
| `Dlg_EditOperationPermissions_Btn_Add.webp` | `WS_Dlg_ShareForFolder_Btn_Add.webp` | `cc7d9834cb43` |
| `Dlg_ProjectOptions_ConnectionMatrix_AD22_5.webp` | `ProjectOptions_ConnectionMatrix_AD21_8.webp` | `0bc1e52e6b96` |
| `schematic__Dlg_ProjectOptions_NetIdentifierScope_AD23.webp` | `Dlg_ProjectOptions_NetIdentifierScope_AD23.webp` | `d8c8aece20dd` |
| `capturing-schematic__Tutorial_Pnl_Properties_Component_Comment_Btn_Visibility_AD24.webp` | `Draftsman_Pnl_Properties_BoardAssemblyView_Title_Btn_Visibility.webp` | `77dc7c231c5c` |
| `Explorer_SettingsButton.webp` | `EP_PreferencesButton.webp` | `b75bf04a6f43` |
| `ExplorerPanelCogButton.webp` | `cogbutton.webp` | `a6eac65d90a0` |
| `File_Import_CAM_AD_20_1.webp` | `Quick_Load_CAM_20_1.webp` | `1201f19bdc3e` |
| `capturing-schematic__Tutorial_ActiveBOM_Btn_SetLineNumbers_AD24.webp` | `Harness_ExGuide_ActiveBOM_Btn_SetLineNumbers_AD25.webp` | `f2447aafdcc7` |
| `schematic__Heirarchy-straight1200.webp` | `Heirarchy-straight1200.webp` | `c50f5d3e3968` |
| `Icon_ColumnFilter_Applied.webp` | `Icon_GridFilter_Applied.webp` | `5f313e078990` |
| `Layer_Types_Detection_CAM_20_1.webp` | `layer_table_detection_ad_20_1.webp` | `51f5f7daa215` |
| `layer_table_ad_20_1.webp` | `Layers_Table_20_1.webp` | `ef1987aecd6b` |
| `MB_Pnl_Properties_CustomPart_LinkedComponents_Add_AD24_5.webp` | `Pnl_Properties_MBS_Module_Entries_Btn_Add.webp` | `d2c843aedf8b` |
| `Video_settings_Output_Type_AD18.webp` | `Output_Type_AD18.webp` | `5ab91fd914f1` |
| `Pnl_Properties_PCB_Locked.webp` | `PCB_Component_Locked.webp` | `9b24db9864cc` |
| `Pnl_Properties_PCB_Unlocked.webp` | `PCB_Component_Unlocked.webp` | `872c04ee3d78` |
| `PR_FilterIcon-notfiltered.webp` | `filterdisabledicon.webp` | `ffd3b60f2d21` |
| `PR_SelectColumnsDlg-DataColumnEnabled.webp` | `SelectColumns_EyeControlEnabled.webp` | `e6030874996c` |
| `Placed%20Parameter%20Set.webp` | `ParameterSetDirective.webp` | `7fb2dfaf9492` |
| `schematic__Pnl_Components_Btn_Categories_AD23.webp` | `Pnl_Components_Btn_Categories_AD23.webp` | `f3ba74c57459` |
| `schematic__Pnl_Components_Btn_ComponentDetails_AD23.webp` | `Pnl_Components_Btn_ComponentDetails_AD23.webp` | `69b0d561c6b8` |
| `schematic__Pnl_Components_Btn_ComponentDetails_Compact_AD23.webp` | `Pnl_Components_Btn_ComponentDetails_Compact_AD23.webp` | `d4f4c1b32199` |
| `schematic__Pnl_Components_Btn_Filters_AD23.webp` | `Pnl_Components_Btn_Filters_AD23.webp` | `306995ff49c1` |
| `capturing-schematic__Tutorial_Pnl_Components_Btn_Operations_AD24.webp` | `Pnl_Components_Btn_Operations_AD24.webp` | `d57d6d855caf` |
| `schematic__Pnl_Components_Btn_SwitchToCompactMode_AD23.webp` | `Pnl_Components_Btn_SwitchToCompactMode_AD23.webp` | `814ac9ee2fe4` |
| `schematic__Pnl_Components_Btn_SwitchToNormalMode_AD23.webp` | `Pnl_Components_Btn_SwitchToNormalMode_AD23.webp` | `850df966e72d` |
| `schematic__Pnl_Components_Categories_AD24_2.webp` | `Pnl_Components_Categories_AD24_2.webp` | `0bb9fd5e0095` |
| `schematic__Pnl_Components_Compare1_AD23.webp` | `Pnl_Components_Compare1_AD23.webp` | `f05b7ff97ea3` |
| `schematic__Pnl_Components_ComponentDetails_AD24_2.webp` | `Pnl_Components_ComponentDetails_AD24_2.webp` | `2267640a086d` |
| `schematic__Pnl_Components_ComponentPlace_AD24_2.webp` | `Pnl_Components_ComponentPlace_AD24_2.webp` | `e45a2f9f3ee4` |
| `schematic__Pnl_Components_Filters1_AD23.webp` | `Pnl_Components_Filters1_AD23.webp` | `a11662632e5f` |
| `schematic__Pnl_Components_NormalCompactModes_AD24_2.webp` | `Pnl_Components_NormalCompactModes_AD24_2.webp` | `4c3301cf1819` |
| `schematic__Pnl_Components_Search1_AD23.webp` | `Pnl_Components_Search1_AD23.webp` | `b354854ed5db` |
| `capturing-schematic__Pnl_Components_Btn_SwitchToCompactMode_AD23.webp` | `Pnl_MPS_Btn_Mode_Normal.webp` | `ac4a3303219b` |
| `searching-acquiring-components__Pnl_Components_Btn_SwitchToCompactMode_AD23.webp` | `Pnl_MPS_Btn_Mode_Normal.webp` | `ac4a3303219b` |
| `schematic__Pnl_Projects_AddNewToProject_Schematic_AD23.webp` | `Pnl_Projects_AddNewToProject_Schematic_AD23.webp` | `67a6794077c2` |
| `Pnl_Properties_ActiveBOM_BOMChecks_Icn_CheckOptions_AD24.webp` | `Pnl_Properties_DocumentOptions_ActiveBOM_Btn_BOMChecks.webp` | `bb642db9b0fa` |
| `schematic__Pnl_Properties_DocumentOptions_SCH_General_General_PageOptions_AD23.webp` | `Pnl_Properties_DocumentOptions_SCH_General_General_PageOptions_AD23.webp` | `ee807bb092eb` |
| `design-environment__Prefs_DlgAccess_AD26.webp` | `Prefs_DlgAccess_AD26.webp` | `03c358d0050d` |
| `schematic__Prefs_Schematic_AD23.webp` | `Prefs_Schematic_AD23.webp` | `c3836839c7fd` |
| `schematic__SCH_CreateSheetFromSheetSymbol_AD23.webp` | `SCH_CreateSheetFromSheetSymbol_AD23.webp` | `cb1d700e15bb` |
| `schematic__SCH_CreateSheetSymbolFromSheet_AD23.webp` | `SCH_CreateSheetSymbolFromSheet_AD23.webp` | `2ba052176bb0` |
| `SGC_DigitalInverter.webp` | `SGC_DigitalNOT.webp` | `a6f30d5ae475` |
| `Sch_Ico_CompileMask_19.webp` | `Sch_Ico_CompileMask.webp` | `ceb99d12f725` |
| `SpnTile_AddSupplierLinksDlg_AD22.webp` | `SpnTile_AD19_1.webp` | `536750c93eb8` |
| `creating-configuring-pcb-document__Tutorial_PCB_Preferences_Defaults_Comment_Btn_Hidden_AD24.webp` | `Tutorial_Pnl_Properties_Component_Comment_Btn_Visibility_Disabled_AD25.webp` | `7075b9a6d913` |
| `Violation_Types_19.webp` | `Violation_Types.webp` | `0ae4f750ef23` |
| `component-placement-routing-board__Tutorial_Btn_Preferences_AD24.webp` | `capturing-schematic__Tutorial_Btn_Preferences_AD24.webp` | `fd53ce757c0d` |
| `creating-configuring-pcb-document__Tutorial_Btn_Preferences_AD24.webp` | `capturing-schematic__Tutorial_Btn_Preferences_AD24.webp` | `fd53ce757c0d` |
| `tutorial__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `schematic__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `pcb-drawing__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `design-environment__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `capturing-schematic__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `connected-workspace__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `verifying-board-design__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `installation-management__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `setting-up-design-constraints__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `searching-acquiring-components__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `component-placement-routing-board__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `creating-configuring-pcb-document__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `creating-project-schematic-document__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `output-documentation-project-release__documentation.svg` | `pcb__documentation.svg` | `9e8c14ac1d5e` |
| `connected-workspace__Generic-Training-Thumbnail-Ess.png` | `pcb__Generic-Training-Thumbnail-Ess.png` | `1d132204ba40` |
| `design-environment__CurrentUserControl_SignIn_AD24.webp` | `tutorial__Tutorial_CurrentUserControl_SignIn_AD24.webp` | `5ad931de3fb3` |
| `design-environment__Dlg_SignIn_Unified_Btn_SignIn_AD24_10.webp` | `tutorial__Dlg_SignIn_Unified_Btn_SignIn_AD24_10.webp` | `cc38fdfb7584` |

## 3. Decode check

PIL was available (`python3 -c "from PIL import Image"` succeeded) — no `file`-magic fallback needed.

- **6688 / 6688 raster files decode (open + full `load()`), 0 failures.**

- Non-raster files (20) are not PIL-decodable and were verified by magic bytes instead: 5 × .mp4, 1 × .pdf, 14 × .svg.

- Post-cleanup re-check: **0 extension/content mismatches remain** across all 6,708 files.

## 4. Doc→pic links

Metric matches the plan: 7618 image links in reference-docs, of which 7531 are relative file links and 17 are `data:` + 8 `null` placeholders in the docs themselves (the plan's 7,556 = relative + placeholders; a further 62 image links point at `http(s)`/`#`/absolute badges and are out of scope).

Pre-cleanup: 7,511 resolved, 20 missing. Of those 20:

- **16 were false negatives** — the pics exist on disk under literal percent-encoded names (e.g. `model%20basics.webp`); the original check only resolved unquoted paths. The corrected checker (try raw URL first, then unquoted) resolves them.

- **3 fixed** — `altium-designer.md` linked `../../reference-pics/…` from the reference-docs root (one `../` too many): `Exploring_AltiumDesigner.webp`, `Schematicroughdraft.webp`, `Workspace_fromss2.webp` → rewritten to `../reference-pics/…`.

- **1 recorded** — `altium-designer/schematic/text-objects.md` → `this.href;`: a JavaScript fragment inside the doc's code sample parsed as a link, not a genuine gap.


Cleanup broke **111 links** (dedupe removed a file a doc linked to; no doc linked to any of the 53 renamed files). All were rewritten to the kept file:

| Markdown file | Old target | New target | Via |
|---|---|---|---|
| `altium-designer/accessing-defining-managing-project-options.md` | `../../reference-pics/Dlg_ProjectOptions_ConnectionMatrix_AD22_5.webp?VersionId=SZr97oQbacbj6F7evG017c8doQNbmEKA` | `../../reference-pics/ProjectOptions_ConnectionMatrix_AD21_8.webp?VersionId=SZr97oQbacbj6F7evG017c8doQNbmEKA` | dedupe |
| `altium-designer/activebom/finalizing-bom.md` | `../../../reference-pics/Pnl_Properties_ActiveBOM_BOMChecks_Icn_CheckOptions_AD24.webp` | `../../../reference-pics/Pnl_Properties_DocumentOptions_ActiveBOM_Btn_BOMChecks.webp` | dedupe |
| `altium-designer/circuit-simulation/generic-components.md` | `../../../reference-pics/SGC_DigitalInverter.webp` | `../../../reference-pics/SGC_DigitalNOT.webp` | dedupe |
| `altium-designer/components-libraries/adding-supply-chain-information-component.md` | `../../../reference-pics/PartChoices_AddButton_19_0.webp?VersionId=eeY8tNWWn8xSaMxa.wLCf8c10hKxNIdg` | `../../../reference-pics/BCE_AddButton_19_0.webp?VersionId=eeY8tNWWn8xSaMxa.wLCf8c10hKxNIdg` | dedupe |
| `altium-designer/components-libraries/adding-supply-chain-information-component.md` | `../../../reference-pics/PartChoices_AddButton_19_0.webp?VersionId=eeY8tNWWn8xSaMxa.wLCf8c10hKxNIdg` | `../../../reference-pics/BCE_AddButton_19_0.webp?VersionId=eeY8tNWWn8xSaMxa.wLCf8c10hKxNIdg` | dedupe |
| `altium-designer/components-libraries/adding-supply-chain-information-component.md` | `../../../reference-pics/PartChoices_AddButton_19_0.webp?VersionId=eeY8tNWWn8xSaMxa.wLCf8c10hKxNIdg` | `../../../reference-pics/BCE_AddButton_19_0.webp?VersionId=eeY8tNWWn8xSaMxa.wLCf8c10hKxNIdg` | dedupe |
| `altium-designer/components-libraries/database-libraries/linking-existing-components-database-link-file.md` | `../../../../reference-pics/DbLink_DataLinkPropertiesDlg_AD18_1.webp` | `../../../../reference-pics/DataLinkPropertiesDlg_AD18_1.webp` | dedupe |
| `altium-designer/components-libraries/linking-supply-chain-data-database-file-based.md` | `../../../reference-pics/SpnTile_AddSupplierLinksDlg_AD22.webp?VersionId=T1_9f4E4TsyOWC5WKVAWCpeRmTAtH1Zm` | `../../../reference-pics/SpnTile_AD19_1.webp?VersionId=T1_9f4E4TsyOWC5WKVAWCpeRmTAtH1Zm` | dedupe |
| `altium-designer/components-libraries/linking-supply-chain-data-database-file-based.md` | `../../../reference-pics/AD-But_AddSoltion.webp?VersionId=PV8u_HTUTCSiYZm3HIWDmNQYKDoPIJvk` | `../../../reference-pics/AD-But_Add.webp?VersionId=PV8u_HTUTCSiYZm3HIWDmNQYKDoPIJvk` | dedupe |
| `altium-designer/components-libraries/pulling-siliconexpert-part-data.md` | `../../../reference-pics/Pnl_Properties_ActiveBOM_BOMChecks_Icn_CheckOptions_AD24.webp` | `../../../reference-pics/Pnl_Properties_DocumentOptions_ActiveBOM_Btn_BOMChecks.webp` | dedupe |
| `altium-designer/components-libraries/pulling-z2data-part-data.md` | `../../../reference-pics/Pnl_Properties_ActiveBOM_BOMChecks_Icn_CheckOptions_AD24.webp?VersionId=mqGFbd_QLgWMdo6y7gDITbbXnBbSbm8Q` | `../../../reference-pics/Pnl_Properties_DocumentOptions_ActiveBOM_Btn_BOMChecks.webp?VersionId=mqGFbd_QLgWMdo6y7gDITbbXnBbSbm8Q` | dedupe |
| `altium-designer/components-libraries/supply-chain-database-workspace-data-synchronization.md` | `../../../reference-pics/PartSync_Pnl_Properties_ParameterPapping_Btn_Remove_AD26_10.webp?s120d1787669502580` | `../../../reference-pics/Dlg_CreateProject_Parameters_Btn_Remove_AD24.webp?s120d1787669502580` | dedupe |
| `altium-designer/components-libraries/workspace-component-templates.md` | `../../../reference-pics/ComponentTypeDialog-PreferencesAccessButton.webp?VersionId=LVdyPnq62z21N6OVzYggPgmu1KktYHEX` | `../../../reference-pics/BCE_ComponentType-PreferencesButton_19_0.webp?VersionId=LVdyPnq62z21N6OVzYggPgmu1KktYHEX` | dedupe |
| `altium-designer/connected-workspace/acquiring-data-using-content-cart.md` | `../../../reference-pics/ContentCart-PrepareCartButton.webp` | `../../../reference-pics/PrepareCartButton.webp` | dedupe |
| `altium-designer/connected-workspace/acquiring-data-using-content-cart.md` | `../../../reference-pics/ContentCart-EditButton.webp` | `../../../reference-pics/EditButton.webp` | dedupe |
| `altium-designer/connected-workspace/acquiring-data-using-content-cart.md` | `../../../reference-pics/ContentCart-DeliverCartButton.webp` | `../../../reference-pics/DeliverCartButton.webp` | dedupe |
| `altium-designer/connected-workspace/defining-lifecycle-definitions.md` | `../../../reference-pics/Definition_EditStateControl_19_0.webp?VersionId=nBBkcWSfaGehIjZHH4qUME7BGlKz0DnR` | `../../../reference-pics/EditControl_19_0.webp?VersionId=nBBkcWSfaGehIjZHH4qUME7BGlKz0DnR` | dedupe |
| `altium-designer/connected-workspace/defining-lifecycle-definitions.md` | `../../../reference-pics/Explorer_SettingsButton.webp?VersionId=DApCUxzhlg2WyEhwamp8OZczpUjVszYD` | `../../../reference-pics/EP_PreferencesButton.webp?VersionId=DApCUxzhlg2WyEhwamp8OZczpUjVszYD` | dedupe |
| `altium-designer/connected-workspace/items/creating-editing-content.md` | `../../../../reference-pics/ExplorerPanelCogButton.webp?VersionId=yFwameqcuJWLhB1IyR.R9JIGz3PfaMG8` | `../../../../reference-pics/cogbutton.webp?VersionId=yFwameqcuJWLhB1IyR.R9JIGz3PfaMG8` | dedupe |
| `altium-designer/connected-workspace/items.md` | `../../../reference-pics/ExplorerPanelCogButton.webp?VersionId=32e40YWjRrVN1qZEAiY5tEIO3QK8.Uh4` | `../../../reference-pics/cogbutton.webp?VersionId=32e40YWjRrVN1qZEAiY5tEIO3QK8.Uh4` | dedupe |
| `altium-designer/connected-workspace/setting-global-operation-permissions.md` | `../../../reference-pics/Dlg_EditOperationPermissions_Btn_Add.webp?s418d1791379112915` | `../../../reference-pics/WS_Dlg_ShareForFolder_Btn_Add.webp?s418d1791379112915` | dedupe |
| `altium-designer/design-environment.md` | `../../reference-pics/design-environment__CurrentUserControl_SignIn_AD24.webp` | `../../reference-pics/tutorial__Tutorial_CurrentUserControl_SignIn_AD24.webp` | dedupe |
| `altium-designer/design-environment.md` | `../../reference-pics/design-environment__Dlg_SignIn_Unified_Btn_SignIn_AD24_10.webp` | `../../reference-pics/tutorial__Dlg_SignIn_Unified_Btn_SignIn_AD24_10.webp` | dedupe |
| `altium-designer/design-environment.md` | `../../reference-pics/design-environment__ActiveWorkspaceControl_NotConnected_AD23.webp` | `../../reference-pics/ActiveWS_NotConnected_AD22.webp` | dedupe |
| `altium-designer/design-environment.md` | `../../reference-pics/design-environment__ActiveWorkspaceControl_Connected_AD23.webp` | `../../reference-pics/ActiveWS_Connected_AD22.webp` | dedupe |
| `altium-designer/harness-design/validating.md` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/harness-design/wiring-diagram.md` | `../../../reference-pics/Harness_WD_Dlg_ECO_Btn_ExecuteChanges_AD25.webp?s482d1733134809259` | `../../../reference-pics/Dlg_ECO_Btn_ExecuteChanges.webp?s482d1733134809259` | dedupe |
| `altium-designer/harness-design.md` | `../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/harness-design.md` | `../../reference-pics/capturing-schematic__Tutorial_Pnl_Properties_Component_Comment_Btn_Visibility_AD24.webp` | `../../reference-pics/Draftsman_Pnl_Properties_BoardAssemblyView_Title_Btn_Visibility.webp` | dedupe |
| `altium-designer/harness-design.md` | `../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/harness-design.md` | `../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/installation-management/installing-agile.md` | `../../../reference-pics/creating-configuring-pcb-document__Tutorial_Btn_Preferences_AD24.webp` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Preferences_AD24.webp` | dedupe |
| `altium-designer/installation-management/installing-develop.md` | `../../../reference-pics/creating-configuring-pcb-document__Tutorial_Btn_Preferences_AD24.webp` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Preferences_AD24.webp` | dedupe |
| `altium-designer/installation-management/licensing-agile.md` | `../../../reference-pics/design-environment__CurrentUserControl_SignIn_AD24.webp` | `../../../reference-pics/tutorial__Tutorial_CurrentUserControl_SignIn_AD24.webp` | dedupe |
| `altium-designer/installation-management/licensing.md` | `../../../reference-pics/design-environment__CurrentUserControl_SignIn_AD24.webp` | `../../../reference-pics/tutorial__Tutorial_CurrentUserControl_SignIn_AD24.webp` | dedupe |
| `altium-designer/interactive-process-workflows/design-reviews.md` | `../../../reference-pics/AN-But_TasklistRefresh.webp` | `../../../reference-pics/AN-But_Refresh.webp` | dedupe |
| `altium-designer/interactive-process-workflows/design-reviews.md` | `../../../reference-pics/AN-But_TasklistRefresh.webp` | `../../../reference-pics/AN-But_Refresh.webp` | dedupe |
| `altium-designer/multi-board-design/logical-system/validating.md` | `../../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/multi-board-design/logical-system.md` | `../../../reference-pics/Pnl_Properties_MBS_Module_Entries_Btn_Remove.webp?s120d1749737035875` | `../../../reference-pics/Dlg_CreateProject_Parameters_Btn_Remove_AD24.webp?s120d1749737035875` | dedupe |
| `altium-designer/multi-board-design/logical-system.md` | `../../../reference-pics/MB_Pnl_Properties_CustomPart_LinkedComponents_Add_AD24_5.webp?s605d1748534454428` | `../../../reference-pics/Pnl_Properties_MBS_Module_Entries_Btn_Add.webp?s605d1748534454428` | dedupe |
| `altium-designer/multi-board-design/logical-system.md` | `../../../reference-pics/MB_Pnl_Properties_CustomPart_LinkedComponents_Remove_AD24_5.webp?s372d1748534937834` | `../../../reference-pics/Dlg_CreateProject_Parameters_Btn_Remove_AD24.webp?s372d1748534937834` | dedupe |
| `altium-designer/multi-board-design/physical-assembly/changing-view-design-space.md` | `../../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/multi-board-design/physical-assembly.md` | `../../../reference-pics/creating-configuring-pcb-document__Tutorial_Dlg_ECO_Btn_ExecuteChanges_AD24.webp` | `../../../reference-pics/Dlg_ECO_Btn_ExecuteChanges.webp` | dedupe |
| `altium-designer/multi-board-design.md` | `../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/pcb/high-speed-design/configuring-stackup-controlled-depth-drilling-back-drilling.md` | `../../../../reference-pics/Btn_Features_AD23.webp` | `../../../../reference-pics/Btn_Features.webp` | dedupe |
| `altium-designer/pcb/including-design-details.md` | `../../../reference-pics/Pnl_Properties_PCB_Locked.webp` | `../../../reference-pics/PCB_Component_Locked.webp` | dedupe |
| `altium-designer/pcb/including-design-details.md` | `../../../reference-pics/Pnl_Properties_PCB_Unlocked.webp` | `../../../reference-pics/PCB_Component_Unlocked.webp` | dedupe |
| `altium-designer/pcb/pads-vias.md` | `../../../reference-pics/Btn_ViaUnlocked_AD22.webp` | `../../../reference-pics/Unlock_Icon_AD21.webp` | dedupe |
| `altium-designer/pcb/placing-components.md` | `../../../reference-pics/PCB_Component_Primitives_Strings_Locked.webp?VersionId=lbsnh74ao1zsLY.eV1WLHRWX9i_SXkSp` | `../../../reference-pics/Btn_PCBComponent_Primitives_Locked.webp?VersionId=lbsnh74ao1zsLY.eV1WLHRWX9i_SXkSp` | dedupe |
| `altium-designer/pcb/placing-components.md` | `../../../reference-pics/PCB_Component_Primitives_Strings_Locked.webp?VersionId=lbsnh74ao1zsLY.eV1WLHRWX9i_SXkSp` | `../../../reference-pics/Btn_PCBComponent_Primitives_Locked.webp?VersionId=lbsnh74ao1zsLY.eV1WLHRWX9i_SXkSp` | dedupe |
| `altium-designer/preparing-for-manufacture/cam/imported-data-verification.md` | `../../../../reference-pics/Layer_Types_Detection_CAM_20_1.webp` | `../../../../reference-pics/layer_table_detection_ad_20_1.webp` | dedupe |
| `altium-designer/preparing-for-manufacture/cam/imports-exports.md` | `../../../../reference-pics/CAM_Mischellaneous_AD_20_1.webp` | `../../../../reference-pics/preferences_misc_ad_20_1.webp` | dedupe |
| `altium-designer/preparing-for-manufacture/cam/imports-exports.md` | `../../../../reference-pics/File_Import_CAM_AD_20_1.webp` | `../../../../reference-pics/Quick_Load_CAM_20_1.webp` | dedupe |
| `altium-designer/preparing-for-manufacture/cam/reverse-engineering-pcbs.md` | `../../../../reference-pics/layer_table_ad_20_1.webp` | `../../../../reference-pics/Layers_Table_20_1.webp` | dedupe |
| `altium-designer/preparing-for-manufacture/output-jobs/assembly-data.md` | `../../../../reference-pics/Icon_ColumnFilter_Applied.webp` | `../../../../reference-pics/Icon_GridFilter_Applied.webp` | dedupe |
| `altium-designer/preparing-for-manufacture/output-jobs.md` | `../../../reference-pics/Video_settings_Output_Type_AD18.webp?VersionId=Ks9uuxAJdcbfy7ZwPzEf49gJvqT4hrts` | `../../../reference-pics/Output_Type_AD18.webp?VersionId=Ks9uuxAJdcbfy7ZwPzEf49gJvqT4hrts` | dedupe |
| `altium-designer/query-language.md` | `../../reference-pics/Collapse_Condition.webp` | `../../reference-pics/Contract.webp` | dedupe |
| `altium-designer/query-language.md` | `../../reference-pics/Delete_Condition.webp` | `../../reference-pics/Red_X_DarkGray.webp` | dedupe |
| `altium-designer/query-language.md` | `../../reference-pics/Collapse_Condition.webp` | `../../reference-pics/Contract.webp` | dedupe |
| `altium-designer/query-language.md` | `../../reference-pics/Delete_Condition.webp` | `../../reference-pics/Red_X_DarkGray.webp` | dedupe |
| `altium-designer/sch-pcb/constraint-manager.md` | `../../../reference-pics/ConstaintManager_Search_Remove_AD24_1.webp` | `../../../reference-pics/Dlg_OpenProject_RemoveSearch_AD24_1.webp` | dedupe |
| `altium-designer/sch-pcb/keeping-synchronized.md` | `../../../reference-pics/ProjectOptions-ClassGeneration.webp` | `../../../reference-pics/ClassGeneration_Rooms.webp` | dedupe |
| `altium-designer/schematic/design-reuse/reuse-blocks.md` | `../../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/schematic/design-validation.md` | `../../../reference-pics/Violation_Types_19.webp?VersionId=YvjPTQU3W9.xTuFkZQeqFuGOAuVhnkG9` | `../../../reference-pics/Violation_Types.webp?VersionId=YvjPTQU3W9.xTuFkZQeqFuGOAuVhnkG9` | dedupe |
| `altium-designer/schematic/design-validation.md` | `../../../reference-pics/Connection_Matrix_19.webp?VersionId=Fl92dJPqHjwWh2NpHKfIJUUeZFxukT5u` | `../../../reference-pics/Connection_Matrix.webp?VersionId=Fl92dJPqHjwWh2NpHKfIJUUeZFxukT5u` | dedupe |
| `altium-designer/schematic/directives.md` | `../../../reference-pics/Sch_Ico_CompileMask_19.webp?VersionId=.EiFU8nt5vZ5HjV9waavGPgZe2EC5gHG` | `../../../reference-pics/Sch_Ico_CompileMask.webp?VersionId=.EiFU8nt5vZ5HjV9waavGPgZe2EC5gHG` | dedupe |
| `altium-designer/schematic/directives.md` | `../../../reference-pics/Placed%20Parameter%20Set.webp?VersionId=vns3tsMlCaI_jTzBppEYMTtrgBUxsHBL` | `../../../reference-pics/ParameterSetDirective.webp?VersionId=vns3tsMlCaI_jTzBppEYMTtrgBUxsHBL` | dedupe |
| `altium-designer/schematic/part-requests.md` | `../../../reference-pics/PR_SelectColumnsDlg-DataColumnEnabled.webp?VersionId=BQRJxEfHo8oTHQ092bvQDMwptq0XcLeU` | `../../../reference-pics/SelectColumns_EyeControlEnabled.webp?VersionId=BQRJxEfHo8oTHQ092bvQDMwptq0XcLeU` | dedupe |
| `altium-designer/schematic/part-requests.md` | `../../../reference-pics/PR_FilterIcon-notfiltered.webp?VersionId=pGY3OejOC50m42JACdtGiw4XjKrr7vbl` | `../../../reference-pics/filterdisabledicon.webp?VersionId=pGY3OejOC50m42JACdtGiw4XjKrr7vbl` | dedupe |
| `altium-designer/schematic/placed-components.md` | `../../../reference-pics/PlaceButton_AD21.webp?VersionId=mXgdSFyQvEDfqvlVaFKl1KL61jcEkFRY` | `../../../reference-pics/AD-But_Place.webp?VersionId=mXgdSFyQvEDfqvlVaFKl1KL61jcEkFRY` | dedupe |
| `altium-designer/schematic/placed-components.md` | `../../../reference-pics/Details.webp?VersionId=.Fh7htK_wdqQtG2iVgzGj8rS6fm9lsPA` | `../../../reference-pics/info.webp?VersionId=.Fh7htK_wdqQtG2iVgzGj8rS6fm9lsPA` | dedupe |
| `altium-designer/schematic/placed-components.md` | `../../../reference-pics/Details.webp?VersionId=.Fh7htK_wdqQtG2iVgzGj8rS6fm9lsPA` | `../../../reference-pics/info.webp?VersionId=.Fh7htK_wdqQtG2iVgzGj8rS6fm9lsPA` | dedupe |
| `altium-designer/signing-in-altium-account.md` | `../../reference-pics/design-environment__CurrentUserControl_SignIn_AD24.webp` | `../../reference-pics/tutorial__Tutorial_CurrentUserControl_SignIn_AD24.webp` | dedupe |
| `altium-designer/signing-in-altium-account.md` | `../../reference-pics/design-environment__Dlg_SignIn_Unified_Btn_SignIn_AD24_10.webp` | `../../reference-pics/tutorial__Dlg_SignIn_Unified_Btn_SignIn_AD24_10.webp` | dedupe |
| `altium-designer/tutorial/capturing-schematic.md` | `../../../reference-pics/creating-configuring-pcb-document__Tutorial_Btn_Preferences_AD24.webp` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Preferences_AD24.webp` | dedupe |
| `altium-designer/tutorial/capturing-schematic.md` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/tutorial/capturing-schematic.md` | `../../../reference-pics/capturing-schematic__Tutorial_Pnl_Components_Btn_Operations_AD24.webp` | `../../../reference-pics/Pnl_Components_Btn_Operations_AD24.webp` | dedupe |
| `altium-designer/tutorial/capturing-schematic.md` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/tutorial/capturing-schematic.md` | `../../../reference-pics/capturing-schematic__Tutorial_Pnl_Properties_Component_Comment_Btn_Visibility_AD24.webp` | `../../../reference-pics/Draftsman_Pnl_Properties_BoardAssemblyView_Title_Btn_Visibility.webp` | dedupe |
| `altium-designer/tutorial/capturing-schematic.md` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/tutorial/capturing-schematic.md` | `../../../reference-pics/capturing-schematic__Tutorial_ActiveBOM_Btn_SetLineNumbers_AD24.webp` | `../../../reference-pics/Harness_ExGuide_ActiveBOM_Btn_SetLineNumbers_AD25.webp` | dedupe |
| `altium-designer/tutorial/component-placement-routing-board.md` | `../../../reference-pics/creating-configuring-pcb-document__Tutorial_Btn_Preferences_AD24.webp` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Preferences_AD24.webp` | dedupe |
| `altium-designer/tutorial/creating-configuring-pcb-document.md` | `../../../reference-pics/creating-configuring-pcb-document__Tutorial_Btn_Preferences_AD24.webp` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Preferences_AD24.webp` | dedupe |
| `altium-designer/tutorial/creating-configuring-pcb-document.md` | `../../../reference-pics/creating-configuring-pcb-document__Tutorial_PCB_Preferences_Defaults_Comment_Btn_Hidden_AD24.webp` | `../../../reference-pics/Tutorial_Pnl_Properties_Component_Comment_Btn_Visibility_Disabled_AD25.webp` | dedupe |
| `altium-designer/tutorial/creating-configuring-pcb-document.md` | `../../../reference-pics/creating-configuring-pcb-document__Tutorial_Dlg_ECO_Btn_ValidateChanges_AD24.webp` | `../../../reference-pics/Dlg_ECO_Btn_ValidateChanges.webp` | dedupe |
| `altium-designer/tutorial/creating-configuring-pcb-document.md` | `../../../reference-pics/creating-configuring-pcb-document__Tutorial_Dlg_ECO_Btn_ExecuteChanges_AD24.webp` | `../../../reference-pics/Dlg_ECO_Btn_ExecuteChanges.webp` | dedupe |
| `altium-designer/tutorial/creating-configuring-pcb-document.md` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/tutorial/creating-configuring-pcb-document.md` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/tutorial/creating-configuring-pcb-document.md` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/tutorial/creating-project-schematic-document.md` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/tutorial/creating-project-schematic-document.md` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/tutorial/pcb-drawing.md` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/tutorial/searching-acquiring-components.md` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/tutorial/searching-acquiring-components.md` | `../../../reference-pics/capturing-schematic__Tutorial_Btn_Panels_AD24.webp` | `../../../reference-pics/Btn_Panels_AD24.webp` | dedupe |
| `altium-designer/tutorial.md` | `../../reference-pics/tutorial__Tutorial_CurrentUserControl_NotSignedIn_AD24.webp` | `../../reference-pics/CurrentUserControl_NotSignedIn_AD24.webp` | dedupe |
| `altium-designer/tutorial.md` | `../../reference-pics/design-environment__Dlg_SignIn_Unified_Btn_SignIn_AD24_10.webp` | `../../reference-pics/tutorial__Dlg_SignIn_Unified_Btn_SignIn_AD24_10.webp` | dedupe |
| `altium-designer/tutorial.md` | `../../reference-pics/tutorial__Tutorial_CurrentUserControl_Licenses_AD24.webp` | `../../reference-pics/CurrentUserControl_Licenses_AD24.webp` | dedupe |
| `altium-designer/workspace-access.md` | `../../reference-pics/tutorial__Tutorial_CurrentUserControl_NotSignedIn_AD24.webp` | `../../reference-pics/CurrentUserControl_NotSignedIn_AD24.webp` | dedupe |
| `altium-designer/workspace-access.md` | `../../reference-pics/tutorial__Tutorial_CurrentUserControl_NotSignedIn_AD24.webp` | `../../reference-pics/CurrentUserControl_NotSignedIn_AD24.webp` | dedupe |
| `altium-designer.md` | `../../reference-pics/Exploring_AltiumDesigner.webp` | `../reference-pics/Exploring_AltiumDesigner.webp` | depth |
| `altium-designer.md` | `../../reference-pics/Schematicroughdraft.webp` | `../reference-pics/Schematicroughdraft.webp` | depth |
| `altium-designer.md` | `../../reference-pics/Workspace_fromss2.webp` | `../reference-pics/Workspace_fromss2.webp` | depth |
| `altium-designer/accessing-defining-managing-project-options.md` | `../../reference-pics/Dlg_ProjectOptions_ConnectionMatrix_AD22_5.webp?VersionId=SZr97oQbacbj6F7evG017c8doQNbmEKA` | `../../reference-pics/ProjectOptions_ConnectionMatrix_AD21_8.webp?VersionId=SZr97oQbacbj6F7evG017c8doQNbmEKA` | dedupe (outer `[![img](x)](full)` link) |
| `altium-designer/preparing-for-manufacture/cam/imported-data-verification.md` | `../../../../reference-pics/Layer_Types_Detection_CAM_20_1.webp` | `../../../../reference-pics/layer_table_detection_ad_20_1.webp` | dedupe (outer `[![img](x)](full)` link) |
| `altium-designer/preparing-for-manufacture/cam/imports-exports.md` | `../../../../reference-pics/CAM_Mischellaneous_AD_20_1.webp` | `../../../../reference-pics/preferences_misc_ad_20_1.webp` | dedupe (outer `[![img](x)](full)` link) |
| `altium-designer/preparing-for-manufacture/cam/imports-exports.md` | `../../../../reference-pics/File_Import_CAM_AD_20_1.webp` | `../../../../reference-pics/Quick_Load_CAM_20_1.webp` | dedupe (outer `[![img](x)](full)` link) |
| `altium-designer/preparing-for-manufacture/cam/reverse-engineering-pcbs.md` | `../../../../reference-pics/layer_table_ad_20_1.webp` | `../../../../reference-pics/Layers_Table_20_1.webp` | dedupe (outer `[![img](x)](full)` link) |
| `altium-designer/sch-pcb/keeping-synchronized.md` | `../../../reference-pics/ProjectOptions-ClassGeneration.webp` | `../../../reference-pics/ClassGeneration_Rooms.webp` | dedupe (outer `[![img](x)](full)` link) |
| `altium-designer/schematic/design-validation.md` | `../../../reference-pics/Violation_Types_19.webp?VersionId=YvjPTQU3W9.xTuFkZQeqFuGOAuVhnkG9` | `../../../reference-pics/Violation_Types.webp?VersionId=YvjPTQU3W9.xTuFkZQeqFuGOAuVhnkG9` | dedupe (outer `[![img](x)](full)` link) |
| `altium-designer/schematic/design-validation.md` | `../../../reference-pics/Connection_Matrix_19.webp?VersionId=Fl92dJPqHjwWh2NpHKfIJUUeZFxukT5u` | `../../../reference-pics/Connection_Matrix.webp?VersionId=Fl92dJPqHjwWh2NpHKfIJUUeZFxukT5u` | dedupe (outer `[![img](x)](full)` link) |
| `altium-designer/schematic/directives.md` | `../../../reference-pics/Placed%20Parameter%20Set.webp?VersionId=vns3tsMlCaI_jTzBppEYMTtrgBUxsHBL` | `../../../reference-pics/ParameterSetDirective.webp?VersionId=vns3tsMlCaI_jTzBppEYMTtrgBUxsHBL` | dedupe (outer `[![img](x)](full)` link) |

Out of scope: 50 further unresolved links live in the sibling reference trees (`horizon/`, `signex/`, `kicad-source-mirror/`) — pre-existing, none reference `reference-pics/`, untouched.

## Final state

| | Before | After |
|---|---|---|
| `reference-pics/` files | 6,817 | **6,708** (−109 duplicates) |
| Wrong extensions | 53 | **0** |
| Raster decode failures | — | **0** (6,688/6,688 decode) |
| Unresolved doc→pic image links | 20 | **1** (`this.href;` artifact) |

Extension breakdown after cleanup: webp 6,554 · png 67 · gif 35 · jpg 32 · svg 14 · mp4 5 · pdf 1. `reference-docs/`: 424 markdown pages.
