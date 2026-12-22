# Ansys CoDesigner

_Source: https://www.altium.com/documentation/altium-designer/analyzing-pcb/ansys-codesigner_

Due to the complexity of modern electronic products featuring high-speed and RF circuits, intensive communication between PCB and simulation engineers is required during the PCB design process, and this communication should be as clear and simple for both sides as possible. It is not sufficient to export a design changed by the PCB engineer or optimized by the simulation engineer and pass it to the other side – it should also be communicated what has been changed, which is usually done by email or verbally. This approach is imperfect because of the need to track all requests and compare the data manually to decide on design changes or to start a new analysis. These and other related challenges can be overcome by **Ansys CoDesigner** , an interface for transferring printed circuit board designs between the PCB design and simulation domains.
[![](../../../reference-pics/AnsysCoDesigner_combo.webp?VersionId=r2N6grK_d2jw3AjIc0IIs7lkxWsVjx3k)](../../../reference-pics/AnsysCoDesigner_combo.webp?VersionId=r2N6grK_d2jw3AjIc0IIs7lkxWsVjx3k)
This feature is available when the
Ansys CoDesigner
extension (for Altium Designer) and
Altium Link
extension (for Ansys Electronics Desktop) are installed.
## Supported Software
The following simulation platform and its versions are currently supported:
[Ansys Electronics Desktop (AEDT)](https://www.ansys.com/products/electronics) – version 2023 R1, 2023 R2, 2024 R1, 2024 R2, 2025 R1, 2025 R2, 2026 R1
## Installing and Configuring
To access the Ansys CoDesigner in Altium Designer, the **Ansys CoDesigner** software extension must be installed. This extension can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
To access the Ansys CoDesigner in Ansys Electronics Desktop, the **Altium Link** extension must be installed. The process is as follows:
1. Download and unzip the Altium Link extension archive. It can be obtained by contacting [ansyscollaboration@altium.com](mailto:ansyscollaboration@altium.com) (provide the AEDT version used).
2. Make sure the AEDT application is closed.
3. In the unzipped folder, locate the `install_altiumlink.bat` file, right-click it and select **Run as administrator** .
4. Open AEDT and select the **Tools » Layout Links** command from the main menus.
5. On the **Config** tab of the *Layout Links* dialog that opens, click the **Add Link** button, browse to the `\AnsysEM\<version>\Win64` folder of the AEDT program files, and open the `altiumlink.dll` file.
6. On the **Layout Links** tab of the *Layout Links* dialog, make sure the **Altium** link is listed and close the dialog. ![](../../../reference-pics/AnsysCollaboration_LayoutLinks.webp?VersionId=wHyYjprxIdrwFJNQisle_xQk21cmLgaM)
## How it Works
Once the Ansys CoDesigner functionality has been added to the PCB design and simulation software, it can pass design changes back and forth. Design changes are passed through an [Altium 365 Workspace](/documentation/altium-365/workspace) , which acts as a bridge between the two domains. The advantage of passing design changes through a Workspace is the update process becomes *stateless* . That means each side can continue to work independently; there is no need to worry about where the other team is up to in the design/simulation process.
[![](../../../reference-pics/AnsysCollaboration_HowItWorks.webp?VersionId=vHBdqjAqnr8l0KMv_wa6.ADAWbJLDcVx)](../../../reference-pics/AnsysCollaboration_HowItWorks.webp?VersionId=vHBdqjAqnr8l0KMv_wa6.ADAWbJLDcVx)
Ansys CoDesigner facilitates the bi-directional push/pull of design changes between the two domains. From Altium Designer, changes to layer stack and materials, components and primitives are detected and can be applied in AEDT. From AEDT, proposed changes to layer stack and materials can be pushed through the EDB file and detected/applied in Altium Designer. ECAD and simulation engineers can communicate with the commenting system, with each comment thread attached to a specific component in a design. Simulation results can be pushed from AEDT to the Altium 365 Workspace and associated with a revision of the design, with the ability to view through the Workspace’s browser interface and preview within Altium Designer.
## The Collaboration Interface
In Altium Designer, the *Ansys CoDesigner* panel is used to Push and Pull design changes back and forth and display messages. ![](../../../reference-pics/AnsysCoDesignerPanel_23_11.webp?VersionId=yURSX4Z7OOeRfBR8zsp6pQaZv6H9pUA.) The *Ansys CoDesigner* panel is accessed from the PCB editor in Altium Designer by clicking the **Panels** button at the bottom-right of the design space and selecting the **Ansys CoDesigner** option from the menu that appears. Note that you must be connected to a Workspace to access the panel, and the PCB document must be a part of a PCB project stored in this Workspace so you can use the functionality.
In AEDT, dialogs accessed from the Layout Links dialog ( Tools » Layout Links ) or from the Desktop tab of the ribbon when a project is opened are used to: ![](../../../reference-pics/AnsysCollaboration_LayoutLinks_Commands.webp?VersionId=sCNzBzRYhaSUUZ8sOJ9PRSq07nfT.m_i) ![](../../../reference-pics/AEDT_Ribbon_TabAutomation.webp?VersionId=fCPqCVeA98E1CxAU87IQ12TVr8p75pCO)
 
 
C
o
n
n
e
c
t
 
t
o
 
y
o
u
r
 
A
l
t
i
u
m
 
3
6
5
 
W
o
r
k
s
p
a
c
e
 
a
n
d
 
i
m
p
o
r
t
 
a
 
P
C
B
 
d
e
s
i
g
n
 
f
r
o
m
 
i
t
.
 
 
P
u
s
h
 
t
h
e
 
d
e
s
i
g
n
 
t
o
 
a
n
d
 
p
u
l
l
 
i
t
 
f
r
o
m
 
t
h
e
 
W
o
r
k
s
p
a
c
e
.
 
 
E
x
p
l
o
r
e
 
t
h
e
 
h
i
s
t
o
r
y
 
o
f
 
d
a
t
a
 
e
x
c
h
a
n
g
e
 
b
e
t
w
e
e
n
 
A
l
t
i
u
m
 
D
e
s
i
g
n
e
r
 
a
n
d
 
A
E
D
T
.
 
 
A
d
d
 
c
o
m
m
e
n
t
s
 
t
o
 
c
o
m
p
o
n
e
n
t
s
 
i
n
 
t
h
e
 
d
e
s
i
g
n
.
### Pushing Changes from Altium Designer
To push the design from Altium Designer, click the **Push** button in the *Ansys CoDesigner* panel. An editing window appears at the top of the panel. Enter a message about the design change, then click **Send** . The **Latest from Altium Designer** region of the *Ansys CoDesigner* panel will be updated with the details on this push.
[![](../../../reference-pics/AnsysCoDesigner_Push_23_11.webp?VersionId=iJ25vj91B4rn2eE.lSGcfcyJJWNOTFtA)](../../../reference-pics/AnsysCoDesigner_Push_23_11.webp?VersionId=iJ25vj91B4rn2eE.lSGcfcyJJWNOTFtA)
The design can then be imported to AEDT . For a design that has already been imported, the changes can be pulled to AEDT .
Note that when using the Ansys CoDesign functionality, information about simulation models (SPICE, IBIS, etc.) is transferred from the schematics to the PCB when applying the Engineering Change Order. Use the **Changed Simulation Model** comparison type on the [Comparator tab of the Project Options dialog](/documentation/altium-designer/accessing-defining-managing-project-options#comparator) and the **Change Component Simulation Model** modification type on the [ECO Generation tab of the Project Options dialog](/documentation/altium-designer/accessing-defining-managing-project-options#eco_generation) to configure detecting differences in simulation models between the schematics and the PCB and creating ECOs for these differences, respectively.
Learn more about [Keeping the Schematics & PCB Synchronized](/documentation/altium-designer/sch-pcb/keeping-synchronized) .
#### Push and Share to Invite a Simulation Engineer
When you click **Push** in the *Ansys CoDesigner* panel, you can also enable the **Share** option below the **Comment** field to email an invitation to the simulation engineer using the *Share with a Simulation Engineer* dialog that opens after clicking the **Send** button.
[![](../../../reference-pics/AnsysCoDesigner_Push_Share_23_11.webp?VersionId=hXnChZka4Opar9dPGx3vpS9lhk7hACdu)](../../../reference-pics/AnsysCoDesigner_Push_Share_23_11.webp?VersionId=hXnChZka4Opar9dPGx3vpS9lhk7hACdu)
Enter the email address of the simulation engineer and an optional note (if required), then click the **Share** button. You are able to share with a person who is already a member of your Workspace team, another registered Altium user in or outside of your organization, or a user who does not have an Altium account. A notification dialog may pop up to alert you that the user whose email you entered might be outside of your organization – click **OK** to invite them anyway.
![](../../../reference-pics/Dlg_ShareWithASimulationEngineer_OutsideOrganization_AD23_9.webp?VersionId=SmcJVzb5PkEv4nvY5CpEeFYySSqcpIPN)
After a short delay, another dialog will appear to flag that the invitation was sent successfully.
![](../../../reference-pics/Dlg_ShareWithASimulationEngineer_Success_AD23_9.webp?VersionId=DQw7ZgKAJPWQPTce9MIr4rvbxp0ypynC)
As part of the invite process:
A user who is already a member of your Workspace team will have the project shared with them with View rights, and they will receive an invitation email with which to gain access to the project within the Workspace.
A user who is not a member of your Workspace team but has an Altium account (regardless of whether they are in or outside of your organization) will be added as a member of the Workspace team, and the project will be shared with them with View rights. They will receive an invitation email with which they can gain access to the project within the Workspace.
A user with no Altium account will receive an email directing them to an intermediate form to sign up/register for an Altium account. They will be added as a member of the Workspace team upon signing up, and the project will be shared with them with View rights.
Invitation can only be performed by an Administrator for the Workspace.
The simulation engineer will not be able to import the board design in AEDT if the project is not shared with them.
You should sign into your Workspace in your browser and confirm that the invited simulation engineer has been assigned Edit permissions in the project Share dialog. While the simulation engineer will be able to Pull the design with only View permissions, they will not be able to Push changes to the design if the project is not shared with them with Edit permissions.
Note that the user who has no Altium account will be treated as if they were their own personal organization upon signing up. They will not be added to your organization.
### Pulling Changes to Altium Designer
When new changes are pushed from AEDT , the **New changes have been detected** banner automatically appears in the *Ansys CoDesigner* panel. The panel will detail the name of the simulation engineer who performed the Push and the optional comment they entered when they Pushed.
![](../../../reference-pics/AnsysCoDesigner_NewPushDetected_23_11.webp?VersionId=vOU7BP8m6HjzHVyiiRr0uXqs_WX6NLxG)
When the **Pull** button is clicked and if the EDB file has been included in the Push from AEDT, each change that needs to be made to the working file to synchronize it with the snapshot on your Workspace is listed. Each detected difference is listed in the **Changes** list in the panel. Clear the checkbox for each change you do not want to apply. When you are ready, click the **Apply** button to apply all enabled changes to the design.
![](../../../reference-pics/AnsysCoDesigner_Apply_23_11.webp?VersionId=aNlgcOPWYNruQhe2_9pJyQEwk2gIvzuO)
If the simulation results have been included in the Push from AEDT, the **Design Summary** control will be presented in the panel. Click the control to present the simulation results in the *Design Summary* dialog.
[![](../../../reference-pics/Pnl_AnsysCollaboration_OpenDesignSummary_AD23_9.webp?VersionId=x3Z8Z1LepNOpRvvddvSvAKHnbQ6BVNmS)](../../../reference-pics/Pnl_AnsysCollaboration_OpenDesignSummary_AD23_9.webp?VersionId=x3Z8Z1LepNOpRvvddvSvAKHnbQ6BVNmS)
The simulation results can also be accessed in the project's view in the Altium 365 browser interface, in the
Ansys
folder of the
Simulation area
.
### Importing a Design to AEDT
To start working on a PCB design in AEDT, it must be imported to AEDT first. To do this:
1. In the Layout Links dialog ( Tools » Layout Links ), click the [Action] cell for the Altium link on the Layout Links tab and select Projects . Alternatively, click the Projects button on the Desktop tab of the ribbon when a project is opened. The Altium dialog will open.
2. Sign in to your Altium account. Make sure that the **Altium Account** entry is selected in the drop-down at the top of the dialog and click the **Sign In** button. A page will open in your default browser where you can enter your Altium account credentials or use SSO to sign in to your Altium account – [show example](../../../reference-pics/AEDT_SignIn_0709.webp) . The SSO authentication method is supported in AEDT 2024 R1. When connected, use the **Sign Out** button at the top of the *Altium* dialog to sign out from the currently connected Altium account.
3. Select the Workspace where the required project resides from the Workspace drop-down list.
4. Select the project in the **Projects** list and click the **Import** button. Note that the project must be pushed from Altium Designer to be available for import.
5. Save the AEDT project file using the Save As dialog that opens, and then close the Altium dialog.
[![](../../../reference-pics/AEDT_ImportProject_0709.webp?VersionId=dk3a_30Mx1MUjLeQgPmjP26aiHHkkzCN)](../../../reference-pics/AEDT_ImportProject_0709.webp?VersionId=dk3a_30Mx1MUjLeQgPmjP26aiHHkkzCN)
Use the Refresh button in the Altium dialog to update the dialog with the latest data from the connected Workspace.
At a later stage, you can continue working on an imported design by re-opening your working copy of the AEDT project ( File » Open ).
### Pushing Changes from AEDT
To push the design from AEDT:
1. In the Layout Links dialog ( Tools » Layout Links ), click the [Action] cell for the Altium link on the Layout Links tab and select Push/Pull . Alternatively, click the Push/Pull button on the Desktop tab of the ribbon when the project is opened.
2. Use the Comment field at the top of the dialog that opens to add a comment that describes what is included in the Push.
3. Enable the Include EDB file (to push the design changes) and/or Include the Simulation Result (to push the simulation results) options.
4. Click the Push to Altium 365 button. The Latest from Ansys region of the dialog will be updated with the details on this push.
[![](../../../reference-pics/AEDT_PushToA365_0709.webp?VersionId=bQrB0GVPLYEyUcf.CEJkNfXKd6uXW5mZ)](../../../reference-pics/AEDT_PushToA365_0709.webp?VersionId=bQrB0GVPLYEyUcf.CEJkNfXKd6uXW5mZ)
The push will be detected in Altium Designer, and it can be pulled to Altium Designer as described above .
### Pulling Changes to AEDT
When design changes have been pushed from Altium Designer , they can be pulled in AEDT.
1. In the Layout Links dialog ( Tools » Layout Links ), click the [Action] cell for the Altium link on the Layout Links tab and select Push/Pull . Alternatively, click the Push/Pull button on the Desktop tab of the ribbon when the project is opened.
2. Check the **Latest From Altium** region of the dialog that opens for information about the latest push from Altium Designer and click the **Show Changes** button to open the dialog where the differences between the design in the Workspace and the current design in AEDT are described. Use the checkboxes provided on the tabs of the dialog to select changes that you would like to apply to the design in AEDT. Use the **Refresh** button to refresh the **Latest From Altium** region with the latest data.
3. Once the changes are reviewed, click the Apply changes button to apply the changes to the design in AEDT.
[![](../../../reference-pics/AEDT_Pull_0709.webp?VersionId=GLn5nLV2UUK4W5HJy_X8S3UNoyFrasus)](../../../reference-pics/AEDT_Pull_0709.webp?VersionId=GLn5nLV2UUK4W5HJy_X8S3UNoyFrasus)
In all [supported AEDT versions](/documentation/altium-designer/analyzing-pcb/ansys-codesigner#supported-software) , you will need to click the **Apply changes** button on every tab of the *EDB Diff* dialog, in order to pull *all* changes to AEDT.
### Exploring the Exchange History
The history of pushes and pulls of the design is retained.
To examine the history in Altium Designer, click the **History** control to the right of the **Latest from the Ansys** region title in the *Ansys Codesigner* panel. The list of pushes and pulls from both Altium Designer and Ansys will open. Use the ![](../../../reference-pics/Pnl_AnsysCollaboration_ExitHistory_AD23_9.webp?VersionId=6fMPNZ67q2lDAl6P8jYBOf52f2A82pJE) button at the top of the panel to return to the latest changes.
![](../../../reference-pics/AnsysCoDesigner_History_23_11.webp?VersionId=wX6490IyXGvxfdRxiHx9V2Xo6SXaDp94)
To examine the history in AEDT, click the **[Action]** cell for the **Altium** link on the **Layout Links** tab of the *Layout Links* dialog ( **Tools » Layout Links** ) and select **Push/Pull** or **Comment** or click the **Push/Pull** or **Comment** button on the **Desktop** tab of the ribbon. Select the **History** tab of the dialog that opens. Expand an entry for a push/pull to see its details. Use the **Refresh** button to refresh the tab with the latest data.
[![](../../../reference-pics/AEDT_History.webp?VersionId=e6JjZQFyWHDEmfAFqzSevenlgc13zJp7)](../../../reference-pics/AEDT_History.webp?VersionId=e6JjZQFyWHDEmfAFqzSevenlgc13zJp7)
### Adding Comments in Altium Designer and AEDT
Both electrical and simulation engineers can also benefit from the Workspace's support for comments by creating comment threads attached to specific components.
In Altium Designer, the existing comments are available through the *Comments and Tasks* panel.
To add a new comment to a component on the PCB, click the **Comments** button at the top of the panel, hover the cursor over a component in the design space so it is highlighted with a blue border, and click. In the comment entry dialog that opens, type the comment and click **Post** . [![](../../../reference-pics/Pnl_CommentsAndTasks_AddComment_AD23_9.webp?VersionId=vQumgFp4MieJnlC_1X_mmZENJzk9EtGP)](../../../reference-pics/Pnl_CommentsAndTasks_AddComment_AD23_9.webp?VersionId=vQumgFp4MieJnlC_1X_mmZENJzk9EtGP)
To reply to a comment, select the comment entry in the *Comments and Tasks* panel, type the reply in the provided text field in the comment entry dialog, and click **Reply** . The reply will be added to the comment thread. [![](../../../reference-pics/Pnl_CommentsAndTasks_ReplyThread_AD23_9.webp?VersionId=iZ4u0cBwQ30lFrpoSqlQNk2u9RWUiCfP)](../../../reference-pics/Pnl_CommentsAndTasks_ReplyThread_AD23_9.webp?VersionId=iZ4u0cBwQ30lFrpoSqlQNk2u9RWUiCfP)
Refer to the [Document Commenting](/documentation/altium-designer/document-commenting) page to learn more.
In AEDT, comment threads are managed through the **Comments** tab of the *Altium* dialog accessed by clicking the **[Action]** cell for the **Altium** link on the **Layout Links** tab of the *Layout Links* dialog ( **Tools » Layout Links** ) and selecting **Comment** . The list at the upper part of the dialog presents the existing comment threads for the project.
To add a comment to a component in AEDT:
1. Select a specific component in the Components panel ( View » Components ) or in the design space.
2. In the Layout Links dialog ( Tools » Layout Links ), click the [Action] cell for the Altium link on the Layout Links tab and select Comment .
3. Type the comment in the Comment field at the lower part of the dialog that opens.
4. Click the Create Thread button. A new thread will be added to the list.
[![](../../../reference-pics/AEDT_CreateThread_0709.webp?VersionId=9aBl.CGQvSyZv5Oy2V8pk3xE762HUMEj)](../../../reference-pics/AEDT_CreateThread_0709.webp?VersionId=9aBl.CGQvSyZv5Oy2V8pk3xE762HUMEj)
To reply to an existing thread from AEDT:
1. Select a numbered comment entry in the list on the Comments tab of the Altium dialog.
2. Type the reply in the Comment field at the lower part of the dialog.
3. Click the Reply Thread button. A new reply will be added under the entry of the related comment thread in the list.
[![](../../../reference-pics/AnsysCollaboration_ReplyComment.webp?VersionId=Fl4vsajSbHZ5U4O1CkTuqE622hgQUYK5)](../../../reference-pics/AnsysCollaboration_ReplyComment.webp?VersionId=Fl4vsajSbHZ5U4O1CkTuqE622hgQUYK5)
Once added, new threads and replies added from AEDT will be available in Altium Designer's Comments and Tasks panel.
To refresh the Comments tab of the Altium dialog with new comments and replies added from Altium Designer, click the Refresh button.
Enable the Unresolved Only option in the Altium dialog to hide comment threads that have been marked as resolved (in Altium Designer) from the list.
Use the right-click menu of a selected entry for a comment and comment thread in the Altium dialog to delete this entry, select the related component, or zoom in on the component in the design space.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.