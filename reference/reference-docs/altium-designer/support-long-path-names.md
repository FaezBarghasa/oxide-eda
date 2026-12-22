# Support for Long Path Names

_Source: https://www.altium.com/documentation/altium-designer/support-long-path-names_

Starting from Windows 10 version 1607, MAX_PATH limitations have been removed from common Win32 file and directory functions. However, you must opt-in to the new behavior by changing a registry key to enable support for actions when a file path with the file name exceeds 256 characters, such as:
Opening a project from the connected Workspace.
Making a local project available in the Workspace.
Changing the folder path in an Outjob file.
Generating outputs using an Outjob file or the Project Releaser .
Saving a project as a project template to the Workspace.
**WARNING:** Modifying the registry improperly can result in Windows becoming unusable. Use the Registry Editor only at your own risk and only after backing up the registry as outlined in the Microsoft article [How to back up and restore the registry in Windows](https://support.microsoft.com/kb/322756) .
The long path support is in Open Beta and available when the `System.LongPathsSupport` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) . The option is available in the dialog only after applying a change to the registry as described below.
When releasing a project that uses a long path to an Enterprise Server Workspace, the PC where the Altium On-Prem Enterprise Server is installed should also be configured: [learn more](/documentation/enterprise-server/support-long-path-names) .
1. Click **Search** (shortcut: **Win+S** ), type `regedit.exe` and then press **Enter** . ![](../../reference-pics/AccessRegedit_Win10.webp)
2. In the Registry Editor, navigate to the following location: Computer\HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\FileSystem .
3. Right-click the entry named LongPathsEnabled and select Modify .
4. Set the **Value data** to `1` and click **OK** . [![](../../reference-pics/Regedit_LongPathEnabled_Modify_Win10.webp)](../../reference-pics/Regedit_LongPathEnabled_Modify_Win10.webp) If the registry key does not exist, the entry can be added by doing the following: With the `FileSystem` folder selected, right-click in the empty space of the **Name** column where the registry keys are located, and select **New » DWORD (32-bit) Value** from the context menu. Name the key `LongPathsEnabled` and press **Enter** . Right-click the entry named `LongPathsEnabled` and select **Modify** . Set the **Value data** to `1` and click **OK** . This registry key can also be controlled via Group Policy at `Computer Configuration > Administrative Templates > System > Filesystem > Enable Win32 long paths` . Learn more about how to [Enable Long Paths in Windows 10, Version 1607, and Later](https://learn.microsoft.com/en-us/windows/win32/fileio/maximum-file-path-limitation?tabs=registry#enable-long-paths-in-windows-10-version-1607-and-later) .
5. Restart the PC.
6. In Altium Designer, enable the System.LongPathsSupport option in the Advanced Settings dialog and restart Altium Designer.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.