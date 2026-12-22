# Configuring and Administrating Your Workspace

_Source: https://www.altium.com/documentation/altium-designer/connected-workspace_

![](../../reference-pics/connected-workspace__Configuration_fromss.webp)
Your [connected Workspace](/documentation/altium-designer#designing_with_a_connected_workspace) can be configured to provide the best productivity and work consistency for the entire design team. Some Workspace configuration aspects can be set up directly from Altium Designer, including:
Managing Workspace folder structure
Creating and managing the Workspace content
Managing global-level operation permissions
Managing access to the Workspace content
Managing Revision Naming Schemes
Managing Lifecycle Definitions , etc.
The *Explorer* panel provides a direct interface to your connected Workspace. From the *Explorer* panel, you can perform many activities, including:
Creating and managing the organizational structure used in the Workspace.
Creating any number of Items, each representative of a design object.
Direct editing and placement of Item Revisions.
Reviewing and managing the lifecycle of Item revisions.
Interrogating the usage of a particular Item revision (Where-Used).
Browsing and managing Part Choice information for Workspace Components.
Downloading stored data, including data generated through the release of board design projects.
[![The Explorer panel gives access to data stored in a Workspace.](../../reference-pics/connected-workspace__Pnl_Explorer_AD22_4.webp)](../../reference-pics/connected-workspace__Pnl_Explorer_AD22_4.webp)
The *Explorer* panel gives access to data stored in a Workspace.
The *Explorer* panel becomes your trusty right-hand, presenting a collection of features that can really enhance your productivity when working with the Workspace through Altium Designer.
To access the *Explorer* panel, the **Explorer** software extension must be installed. This extension is installed with Altium Designer by default. It can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
For your day-to-day activities in the realm of component management, you'll make frequent use of the [Components panel](/documentation/altium-designer/schematic/searching-placing-components) . This panel provides a powerful interface with which to interact with all your components. For your Workspace components, the panel provides a filter-based parametric (faceted) search capability, for specifying target component parameters. In addition, the panel also offers options to edit a Workspace component through the Component Editor (in its *Single Component Editing* mode), view the component in its source Workspace, and perform component management functions such as component creation and cloning, or editing the selected component's Part Choices and Type. In short, the *Components* panel offers a streamlined, targeted interface to aid your component management activities, without having to venture into the *Explorer* panel.
See [Building & Maintaining Your Components and Libraries](/documentation/altium-designer/components-libraries#WSL) for information about using and managing Workspace components in Altium Designer.
Notes on working with the *Explorer* panel:
While the majority of your day-to-day working with your Workspace will be through the *Components* panel or *Explorer* panel, there will also be occasions when you need to interact with the Workspace through its browser interface – especially for administrative purposes. For more information, see *Exploring the Browser-based Interface* ( [Altium 365 Workspace](/documentation/altium-365/exploring-browser-based-interface) , [Enterprise Server Workspace](/documentation/enterprise-server/browser-based-access-management) ).
When working with Workspace components in the *Explorer* and *Components* panels, it is important to note that:
 
 
T
h
e
 
c
o
n
t
e
n
t
 
o
f
 
C
o
m
p
o
n
e
n
t
 
F
o
l
d
e
r
s
 
i
n
 
t
h
e
 
*
E
x
p
l
o
r
e
r
*
 
p
a
n
e
l
 
i
s
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
w
h
a
t
 
h
a
s
 
b
e
e
n
 
c
o
p
i
e
d
/
i
m
p
o
r
t
e
d
 
i
n
t
o
 
t
h
a
t
 
f
o
l
d
e
r
.
 
 
T
h
e
 
c
o
n
t
e
n
t
 
o
f
 
c
o
m
p
o
n
e
n
t
 
*
*
C
a
t
e
g
o
r
i
e
s
*
*
 
i
n
 
t
h
e
 
[
C
o
m
p
o
n
e
n
t
s
 
p
a
n
e
l
]
(
/
d
o
c
u
m
e
n
t
a
t
i
o
n
/
a
l
t
i
u
m
-
d
e
s
i
g
n
e
r
/
s
c
h
e
m
a
t
i
c
/
s
e
a
r
c
h
i
n
g
-
p
l
a
c
i
n
g
-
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
)
 
i
s
 
d
e
t
e
r
m
i
n
e
d
 
b
y
 
C
o
m
p
o
n
e
n
t
 
T
y
p
e
 
p
a
r
a
m
e
t
e
r
 
s
e
t
t
i
n
g
 
o
f
 
e
a
c
h
 
c
o
m
p
o
n
e
n
t
.
Besides the standard ways of accessing a panel (from the **Panels** button at the bottom right of the design space or the **View » Panels** menu), the *Explorer* panel can also be accessed by clicking the Active Workspace control at the top right of the design space when actively connected to a Workspace (e.g., ![](../../reference-pics/connected-workspace__CurrentWorkspaceConnection-connected.webp) for an Altium 365 Workspace or ![](../../reference-pics/connected-workspace__CurrentOnsiteWorkspaceConnection-connected.webp) for an Enterprise Server Workspace) and clicking the entry of the currently connected Workspace highlighted in the associated menu (and distinguished by the ![](../../reference-pics/connected-workspace__ConnectedA365WSIcon.webp) / ![](../../reference-pics/connected-workspace__ConnectedOnSiteWSIcon.webp) icon).
A variation of the *Explorer* panel that is essentially a 'trimmed-down' version and titled *Choose Item* is opened in some instances, for example, when you need to choose a model or template. For example: from the Schematic editor when using the **Choose manually** command from the right-click menu of the [Item Manager dialog](/documentation/altium-designer/schematic/item-manager) .
When performing a search in the panel, the results default to showing the latest version only.
**Choosing the Browsable Workspace**
The *Explorer* panel can only interface to one Workspace at a time. The field at the top-left of the panel indicates the currently active Workspace – the Workspace whose content you will be able to browse and modify. To select a different Workspace, click on the Workspace name and choose a different Workspace from those currently connected.
![Access controls for changing the browsable Workspace.](../../reference-pics/connected-workspace__CheckingCurrentWorkspace-fromexplorerpanel_AD21_7.webp)
Access controls for changing the browsable Workspace.
All currently connected Workspaces – the currently active Workspace and those from the
Known Servers
list for your instance of Altium Designer – are presented on the
Data Management – Servers page
of the
Preferences
dialog. Note that in the
Explorer
panel all connected Workspace will be listed, but only one will be active and is distinguished by the inclusion of the
icon, and its name in bold.
If you are signed in to your Altium account and are attempting to open the *Explorer* panel but you are not currently connected to a Workspace, the panel will present a list of known Workspaces, which you may choose from to connect and ultimately view the contents of the panel.
If you are not signed in to your Altium account nor connected to a Workspace, you will be asked to sign in with your Altium account or register one to view the contents of the panel. Select **Sign in** to open the [Sign In dialog](/documentation/altium-designer/signing-in-altium-account) , where you can sign in to your Altium account. Select **register** to be redirected to the [Altium 365 registration page](https://365.altium.com/signup) , where you may register or sign in with your Altium account credentials.
The *Content Vault replaced with Manufacturer Part Search* dialog opens if **Learn more** is selected from the **Looking for Altium Content Vault?** window in the top-left corner.
![](../../reference-pics/connected-workspace__ContentVaultreplacedwithMPS_AD21.webp)
As the dialog states, items in the Content Vault are now part of the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) . Click **Proceed with Search** to open the panel and search for the required item. You can read about the *Manufacturer Part Search* panel by clicking **Learn More** .
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.