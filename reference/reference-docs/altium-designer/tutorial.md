# Tutorial - A Complete Design Walkthrough with Altium Designer

_Source: https://www.altium.com/documentation/altium-designer/tutorial_

Welcome to the world of electronic product development in Altium's world-class electronic design software. This tutorial will help you get started by taking you through the entire process of designing a simple PCB – from idea to output files.
## The Design
The design for which you will be creating the schematic and designing a printed circuit board (PCB) is a simple astable multivibrator. The circuit is shown below; it uses two general-purpose NPN transistors configured as a self-running astable multivibrator.
[![Circuit for the multivibrator](../../reference-pics/tutorial__Tutorial_Schematic_Draft.webp)](../../reference-pics/tutorial__Tutorial_Schematic_Draft.webp)
Circuit for the multivibrator
![Animation of the designed PCB](../../reference-pics/tutorial__Assembly.gif)
Animation of the designed PCB
This tutorial focuses on using Altium Designer with a connected Workspace – the most streamlined and empowered environment for your design needs. To complete this tutorial, you will need to be connected to a Workspace. It is assumed that your Workspace has been activated/installed with the sample data.
## Signing In to an Altium Account
*Main pages:* [Signing in to Your Altium Account](/documentation/altium-designer/signing-in-altium-account)
First, you need to connect to your Altium Account if you have not already. Your Altium Account provides access to Altium on-demand services, including a connection to an Altium 365 Workspace and manufacturer part data.
When you are not signed in to an Altium Account, the Current User control at the top right of the design space is presented as ![](../../reference-pics/CurrentUserControl_NotSignedIn_AD24.webp) .
### Signing In to an Altium Account in Altium Designer Develop
1. Click the Current User control at the top right of the design space and then select the ![](../../reference-pics/tutorial__Tutorial_CurrentUserControl_SignIn_AD24.webp) entry from the associated menu. ![](../../reference-pics/tutorial__Tutorial_CurruntUser_SignIn_ADD.webp)
2. The *Sign In* dialog will appear ( ![](../../reference-pics/tutorial__Dlg_SignIn_ADD.webp) ) , and a new page will open in your default browser from which you can sign in to your Altium Account.
3. Once you are signed in, the Current User control will change to reflect that you have signed in to your Altium Account by displaying your Altium profile picture, or avatar (e.g., ![](../../reference-pics/tutorial__Tutorial_CurrentUserControl_SignedIn_AD24.webp) ). ![](../../reference-pics/tutorial__Tutorial_SignedIn_ADD.webp)
### Signing In to an Altium Account in Altium Designer Agile or Altium Designer
1. Click the Current User control at the top right of the design space and then select the ![](../../reference-pics/tutorial__Tutorial_CurrentUserControl_SignIn_AD24.webp) entry from the associated menu. ![](../../reference-pics/tutorial__Tutorial_CurruntUser_SignIn_AD24.webp)
2. In the *Sign In* dialog that opens, click the ![](../../reference-pics/tutorial__Dlg_SignIn_Unified_Btn_SignIn_AD24_10.webp) button to open a new page in your default browser from which you can sign in to your Altium Account. ![](../../reference-pics/tutorial__Tutorial_Dlg_SignIn_Unified_AD24_10.webp)
3. Once you are signed in, the Current User control will change to reflect that you have signed in to your Altium Account by displaying your Altium profile picture, or avatar (e.g., ![](../../reference-pics/tutorial__Tutorial_CurrentUserControl_SignedIn_AD24.webp) ). ![](../../reference-pics/tutorial__Tutorial_SignedIn_AD24.webp)
4. Make sure that you are using a valid license. License selection is performed on the License Management view accessed by clicking the Current User control and selecting the ![](../../reference-pics/CurrentUserControl_Licenses_AD24.webp) entry from the associated menu. [![](../../reference-pics/tutorial__Tutorial_LicenseManagement_Access_ADA.webp)](../../reference-pics/tutorial__Tutorial_LicenseManagement_Access_ADA.webp) Refer to the [License Management in Altium Designer Agile](/documentation/altium-designer/installation-management/licensing-agile) or [License Management in Altium Designer](/documentation/altium-designer/installation-management/licensing) page to learn more about available license types and how to manage them.
5. Close the License Management view by right-clicking its tab at the top of the design space and selecting the **Close License Management** command from the context menu. ![](../../reference-pics/tutorial__Tutorial_LicenseManagement_Close_AD24.webp)
## Connecting to a Workspace
*Main pages:* [Accessing Your Workspace](/documentation/altium-designer/workspace-access) , [Designing with a Connected Workspace](/documentation/altium-designer#designing_with_a_connected_workspace)
Altium Designer can connect to a Workspace to provide a single, secure data source and storage while affording unparalleled collaboration. It could be an Altium 365 Workspace ( *Altium Develop Workspace* , *Altium Agile Teams Workspace* , *Altium Agile Enterprise Workspace* ) – a Workspace hosted on the [Altium 365 cloud-based infrastructure platform](/documentation/altium-365) , or an *Enterprise Server Workspace* – a Workspace provided through the [Altium On-Prem Enterprise Server](/documentation/enterprise-server) , installed and managed by your own IT department.
When you are not connected to a Workspace, the Active Workspace control at the top right of the design space is presented as ![](../../reference-pics/tutorial__Tutorial_ActiveWorkspaceControl_NotConnected_AD24.webp) .
### Connecting to an Altium 365 Workspace
Click the Active Workspace control and then select the entry for the specific Altium 365 Workspace you wish to connect to from the associated menu. The Active Workspace control will change to reflect that you have connected to an Altium 365 Workspace by displaying the name of the Workspace (e.g., ![](../../reference-pics/tutorial__Tutorial_ActiveWorkspaceControl_Connected_A365WS_AD24.webp) ).
![](../../reference-pics/tutorial__Tutorials_ConnectToWS_AD24.webp)
Connecting to your Altium Develop Workspace from Altium Design Develop also provides you with an author seat that allows you to create and edit design content, such as projects and components.
For more information, refer to the [Authoring Access in Altium Designer Develop](/documentation/altium-designer/installation-management/authoring-access-develop) page.
### Connecting to an Enterprise Server Workspace
If you use an Enterprise Server Workspace, you can connect to it from Altium Designer Agile or Altium Designer as follows:
1. Click the Current User control at the top right of the design space (e.g., ![](../../reference-pics/tutorial__Tutorial_CurrentUserControl_SignedIn_AD24.webp) ) and then select the ![](../../reference-pics/tutorial__Tutorial_CurrentUserControl_CustomConnection_AD24.webp) entry from the associated menu. ![](../../reference-pics/tutorial__Tutorial_CurrentUser_ConnectToOnPremWS_AD24.webp)
2. In the *Sign in* dialog that opens, enter the URL for the Workspace ( **Server Address** ) and your Workspace access credentials ( **User Name** and **Password** ), then click the ![](../../reference-pics/tutorial__Tutorial_Dlg_SignIn_OnPrem_Btn_SignIn_AD24.webp) button. The Active Workspace control will change to reflect that you have connected to an Enterprise Server Workspace by displaying the name of the Workspace. ![](../../reference-pics/tutorial__Tutorial_Dlg_SignIn_ConnectedOnPremWS_AD24.webp)
You are ready to begin capturing (drawing) the schematic. The first step is to [create a PCB project](/documentation/altium-designer/tutorial/creating-project-schematic-document) .
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.