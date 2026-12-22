# Working with Publishing Destinations

_Source: https://www.altium.com/documentation/altium-designer/preparing-for-manufacture/design-release/publishing-destinations_

Publishing Destinations offer you the ability to publish release data for a revision of a PCB Fabrication Data Item, PCB Assembly Data Item, or PCB Project Design Item, directly from a [Workspace](/documentation/altium-designer#designing_with_a_connected_workspace) , or Output Job, to a storage space – such as Box.com, Amazon S3, an FTP server, or a simple folder location on a shared network. This enables you to host generated release data securely, while providing access to it on a global scale. From the manufacturing plant in Japan, to the design teams in Munich, Cambridge, and San Diego, and to the project director flying back and forth between all, the geographically-dispersed 'Product Team' – collectively responsible for getting the product from idea to physical reality – have shared (and controlled) access to view, discuss, and utilize the data to build the Item.
If you are enjoying
Altium 365
and the benefits of an
Altium 365 Workspace
, why not take advantage of superior sharing of release data – through defined
Manufacturing Packages
– facilitated by the Altium 365 platform's
Manufacturing Package Viewer
. Take a look at the section
Global Sharing of Manufacturing Package Data
later in this document, for a teaser of what this offers. Alternatively, jump straight over to the
Global Sharing
section of the dedicated
Altium 365 documentation
.
## Defining Publishing Destinations
Before looking at how the release data for the revision of a supported Item type is actually published, options must first be defined, to set up where that data is to be stored. This is performed from the [Data Management – Publishing Destinations page](/documentation/altium-designer/preferences/data-management#publishing_destinations) of the *Preferences* dialog (click on the ![](../../../../reference-pics/PreferencesAccessControl.webp) control at the top-right of the main design window).
[![Publishing Destinations are specified as part of the Altium Designer preferences.](../../../../reference-pics/PD_PreferencesPage_AD21.webp)](../../../../reference-pics/PD_PreferencesPage_AD21.webp)
Publishing Destinations are specified as part of the Altium Designer preferences.
For each defined publishing destination, the following information is presented:
Name – a meaningful name for the destination. This could, for example, reflect the data to be published to that destination.
**Type** – the type of publishing destination. The following destination types can be defined:
 
 
A
m
a
z
o
n
 
S
3
 
–
 
S
i
m
p
l
e
 
S
t
o
r
a
g
e
 
S
e
r
v
i
c
e
s
 
h
o
s
t
e
d
 
b
y
 
A
m
a
z
o
n
 
A
W
S
 
.
 
 
B
o
x
.
c
o
m
 
–
 
a
 
p
u
b
l
i
s
h
i
n
g
 
d
e
s
t
i
n
a
t
i
o
n
 
h
o
s
t
e
d
 
b
y
 
B
o
x
.
c
o
m
 
.
 
 
F
o
l
d
e
r
 
–
 
a
 
s
i
m
p
l
e
 
f
o
l
d
e
r
 
s
t
r
u
c
t
u
r
e
 
o
n
,
 
f
o
r
 
e
x
a
m
p
l
e
,
 
a
 
s
h
a
r
e
d
 
n
e
t
w
o
r
k
.
 
 
F
T
P
 
–
 
f
o
r
 
u
p
l
o
a
d
i
n
g
 
t
o
 
a
n
 
F
T
P
 
s
t
o
r
a
g
e
 
s
e
r
v
e
r
,
 
o
r
 
a
 
l
o
c
a
t
i
o
n
 
o
n
 
y
o
u
r
 
w
e
b
 
s
i
t
e
.
Status – whether the connection between Altium Designer and the publishing destination is successful ( ![](../../../../reference-pics/PD_PreferencesPage-SuccessfulConnection_19_0.webp) ) or not ( ![](../../../../reference-pics/UnsuccessfulConnection.webp) ). If connection is unsuccessful a comment will be displayed, indicating the problem.
The
Publishing
option on the
System – Network Activity page
of the
Preferences
dialog should be enabled for access to Box.com, Amazon S3 and FTP server Publishing Destinations.
### Adding a new Amazon S3 Publishing Destination
To add a new publishing destination hosted by Amazon Simple Storage Services (S3), click the ![](../../../../reference-pics/AddDestinationButton.webp) button and choose **Amazon S3** from the associated menu – the *Add Amazon S3 Publishing Destination* dialog will appear.
![Define the connection to an Amazon S3 publishing destination.](../../../../reference-pics/PD_AddAmazonS3_19_0.webp)
Define the connection to an Amazon S3 publishing destination.
Define the destination as follows:
1. Give the destination a meaningful Name .
2. Enter your Amazon Web Services Account credentials. You will need an existing Amazon Web Services Account. If you don't already have one, sign up at aws.amazon.com . During your account setup process, you would have created a 20-character Access Key ID (or public key) and a corresponding 40-character Secret Access Key (or private key). You may have more than one of such key pairs. As indicated by the name, your Secret Access Key should be kept secure and only known by you and Amazon Web Services.
3. Specify the name of the bucket which will store the published files. Buckets can be created by tools such as the AWS Management Console . You can optionally specify a sub-folder within the bucket to store your files. Type the path in the Key Prefix field, or click the button to browse and select a folder.
4. Define additional publishing options as required.
5. To manually test the connection, click the button. This is not a requirement however, since the connection will automatically be tested when you click OK .
6. Click OK .
A connection from Altium Designer is made, and an entry will appear for it in the listing of publishing destinations, back on the [Data Management – Publishing Destinations page](/documentation/altium-designer/preferences/data-management#publishing_destinations) of the *Preferences* dialog.
### Adding a new Box.com Publishing Destination
To add a new publishing destination whose folder structure will reside within your cloud-based *Box* (hosted by [Box.com](https://www.box.com) ) click the ![](../../../../reference-pics/AddDestinationButton.webp) button and choose **Box.com** from the associated menu – the *Add Box.com Publishing Destination* dialog will appear.
![Define the connection to a Box.com publishing destination.](../../../../reference-pics/PD_AddBox_19_0.webp)
Define the connection to a Box.com publishing destination.
Define the destination as follows:
1. Give the destination a meaningful Name .
2. Activate your Box.com account. This process allows Altium Designer to access your Box. To activate your `Box.com` account for the first time:
  1. Click the ![](../../../../reference-pics/PD_AddBox_ActivateButton_19_0.webp) button in the **Box.com Account** region of the dialog. The *Activate Box.com Account* dialog will appear, prompting you to login to your account. ![Login to your Box.com account in the Activate Box.com Account dialog](../../../../reference-pics/PD_AddBox_ActivateBoxAccount_19_0.webp)
Login to your `Box.com` account in the *Activate Box.com Account* dialog
  2. Enter your Box.com account credentials, then click Authorize .
  3. Once you are successfully logged in to your Box, click the **Grant access to Box** button to allow the AltiumBoxApplication to have Read/Write access to the Box. ![After logging in, grant the AltiumBoxApplication access to the Box](../../../../reference-pics/PD_AddBox_ActivateBoxAccount-GrantAccess_19_0.webp)
After logging in, grant the AltiumBoxApplication access to the Box
  4. You will automatically be returned to the *Add Box.com Publishing Destination* dialog. The dialog will now reflect your account as activated. ![The Add Box.com Publishing Destination dialog reflecting the Box.com account as activated](../../../../reference-pics/PD_AddBox-Activated_19_0.webp)
The *Add Box.com Publishing Destination* dialog reflecting the `Box.com` account as activated If the Box.com account has been previously activated, you can simply enter the activation key (if you copied it when you first activated the account). To do this, click the ![](../../../../reference-pics/PD_AddBox_EditActivationKeyButton_19_0.webp) button and enter the activation code into the [Box.com Activation Key dialog](../../../../reference-pics/Box.comActivationKey_Dialog_AD19.webp) that appears. If you have lost the original activation key, don't know it, or wish to obtain a new key, you can simply activate again. The account will be activated with a new key and the old key will be invalidated. If you need to access your Box account from multiple computers, or require to connect to multiple publishing folders within the same Box account, you can do so by copying and using your Box.com activation key. To do this, click on the ![](../../../../reference-pics/PD_AddBox_EditActivationKeyButton_19_0.webp) button and copy the key from the *Box.com Activation Key* dialog that appears.
3. Specify the location for storing published data – either an existing, or new folder within your Box – using the **Folder** field in the **Location** region of the dialog. Use the ![](../../../../reference-pics/dotdotdotbutton.webp) button to access the *Choose the Destination Root Folder* dialog, from where you can browse all currently defined folders in your Box, or click ![](../../../../reference-pics/PD_AddBox_NewFolderButton_19_0.webp) to create a new one. Choose the required folder and click **OK** . [![](../../../../reference-pics/PD_AddBox-SpecifyFolder_19_0.webp)](../../../../reference-pics/PD_AddBox-SpecifyFolder_19_0.webp)
4. Define additional publishing options as required.
5. Click OK .
A connection to the nominated folder from Altium Designer is made, and an entry will appear for it in the listing of publishing destinations, back on the [Data Management – Publishing Destinations page](/documentation/altium-designer/preferences/data-management#publishing_destinations) of the *Preferences* dialog.
To use the same Box.com hosted publishing destination for collaboration purposes, it is recommended that you create separate Box.com accounts for each individual user, then add them as a collaborator for the destination's top-level folder. For more information on the types of accounts available, working with an account, and to sign up for an account, go to
www.box.com
.
### Adding a new Folder Publishing Destination
To add a new local folder-based publishing destination, click the ![](../../../../reference-pics/AddDestinationButton.webp) button and choose **Folder** from the associated menu – the *Add Folder Publishing Destination* dialog will appear.
![Define the connection to a folder publishing destination.](../../../../reference-pics/PD_AddFolder_19_0.webp)
Define the connection to a folder publishing destination.
Define the destination as follows:
1. Give the destination a meaningful Name .
2. Specify the location of the root folder. Either enter the location for the folder directly into the Folder field, or click the icon to access the Browse For Folder dialog, from where you can browse for an existing local or network folder, or create a new one, as required.
3. Define additional publishing options as required.
4. Click OK .
A connection to the nominated folder from Altium Designer is made, and an entry will appear for it in the listing of publishing destinations, back on the [Data Management – Publishing Destinations page](/documentation/altium-designer/preferences/data-management#publishing_destinations) of the *Preferences* dialog.
### Adding a new FTP Publishing Destination
To add a new publishing destination hosted by an FTP server, click the ![](../../../../reference-pics/AddDestinationButton.webp) button and choose **FTP** from the associated menu – the *Add FTP Publishing Destination* dialog will appear.
![Define the connection to an FTP server.](../../../../reference-pics/PD_AddFTP_19_0.webp)
Define the connection to an FTP server.
Define the destination as follows:
1. Enter your FTP Account credentials.
  1. Enter the Server Name – this may be an IP address (such as 123.45.1.1 ), a domain name (such as myserver.com ), or a hostname if located on your local area network (such as myserver ).
  2. Enter your User Name and Password to log into your FTP server.
2. Give the destination a meaningful Name .
3. Optionally specify a directory on your FTP server to store the published data. Type the path directly in the Directory field, or click the button to browse and select a folder.
4. Define additional publishing options as required.
5. To manually test the connection, click the button. This is not a requirement however, since the connection will automatically be tested when you click OK .
6. Click OK .
A connection to the nominated folder from Altium Designer is made, and an entry will appear for it in the listing of publishing destinations, back on the [Data Management – Publishing Destinations page](/documentation/altium-designer/preferences/data-management#publishing_destinations) of the *Preferences* dialog.
### Editing the Connection to a Publishing Destination
You can edit the connection to a Publishing Destination at any time, for example if the location of the publishing destination changes. To do this, double-click on the entry for the destination in the listing of destinations, or select the entry and click the ![](../../../../reference-pics/EditConnectionButton.webp) button. A dialog will appear, from where you can modify the connection properties.
### Removing a Publishing Destination
To remove a publishing destination, select its entry in the listing of destinations, then click the ![](../../../../reference-pics/RemoveButton.webp) button.
### Additional Publishing Options
The following additional publishing options are provided (where applicable) when defining a publishing destination:
Zip Contents – enable this option to have data compressed into a zip archive before being published. The zip archive can also be password protected if required. This option is available for all publishing destination types.
Present Contents in a HTML page – enable this option to generate a HTML index page to list the contents of the published data and aid navigation of the files in a web browser. This option is available for Amazon S3, Folder, and FTP publishing destination types.
Only one option can be chosen for a publishing destination at any given time.
[![Example HTML page listing the contents of published data.](../../../../reference-pics/PD_HTMLPublishIndexEx_19_0.webp)](../../../../reference-pics/PD_HTMLPublishIndexEx_19_0.webp)
Example HTML page listing the contents of published data.
## Publishing the Data
With Publishing Destinations defined as required, you are able to publish release data for a board design either from the detailed [Item view](/documentation/altium-designer/connected-workspace/items/accessing-detailed-view) , the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) , or from an [OutputJob file](/documentation/altium-designer/preparing-for-manufacture/output-jobs) :
From the **Item** view, select the specific revision of the Item you wish to publish documents for. Publishing commands are available from the right-click menu for the **Released Documents** region. While you can publish *just* the Released Documents, a command is also available for publishing all documents (released plus the System BOM) in a single hit. To access the **Item** view locate the required Item in the *Explorer* panel, right-click on it, then select **History** from the context menu. The publishing sub-menu lists all available Publishing Destinations, by name, as defined on the [Data Management – Publishing Destinations page](/documentation/altium-designer/preferences/data-management#publishing_destinations) of the *Preferences* dialog. [![Access publishing-related commands for a particular revision of an Item from within the detailed Item view.](../../../../reference-pics/PD_PublishFromItemView_20_1.webp)](../../../../reference-pics/PD_PublishFromItemView_20_1.webp)
Access publishing-related commands for a particular revision of an Item from within the detailed **Item** view.
From the *Explorer* panel, switch to the **Classic** view of the project ( ![](../../../../reference-pics/cogbutton.webp) – **Classic View** ), select the specific revision of the PCB Fabrication Data, PCB Assembly Data, or PCB Project Design Item you wish to publish documents for, and ensure the **Preview** aspect view tab is active. Publishing commands are available from the right-click menu for the **Released Documents** region. Again, while you can publish *just* the Released Documents, a command is also available for publishing all documents (released plus the System BOM) in a single hit. The publishing sub-menu lists all available Publishing Destinations, by name, as defined on the [Data Management – Publishing Destinations page](/documentation/altium-designer/preferences/data-management#publishing_destinations) of the *Preferences* dialog. [![Access publishing-related commands for a particular revision of an Item from within the Explorer panel.](../../../../reference-pics/PD_PublishFromExplorerPanel_20_1.webp)](../../../../reference-pics/PD_PublishFromExplorerPanel_20_1.webp)
Access publishing-related commands for a particular revision of an Item from within the *Explorer* panel.
From an Output Job file, click on the **Generate and publish** control for the required Output Container to access publishing commands. While publishing to a defined Publishing Destination is possible directly from within an Output Job Configuration file, it is advised to publish data only after it has been released to a managed content server, thereby using data that is guaranteed in its integrity, having passed through the rigorous verification and security of the design release process. [![Access publishing commands from within an OutJob file.](../../../../reference-pics/PD_PublishfromOutJob_20_1.webp)](../../../../reference-pics/PD_PublishfromOutJob_20_1.webp)
Access publishing commands from within an OutJob file.
In each case, use the subsequent *Publish to* dialog to define the required destination sub-folder in which to store the data. With a Box publishing destination, if sharing the publishing data with others, you can also enter their email addresses, separated by commas, into the appropriate text field of the *Publish to Box* dialog.
[![Four variations of the Publish to Folder dialog](../../../../reference-pics/Dlg_PublishTo.webp)](../../../../reference-pics/Dlg_PublishTo.webp)
Four variations of the *Publish to Folder* dialog
Once published, set access rights for the folder, FTP site or Amazon S3 area as required (and if not already), then communicate availability of data to the required people. With a Box publishing destination, determine – through email – with whom to share the published data, at the time of publishing (in the *Publish to* dialog).
## Global Sharing of Manufacturing Package Data
![](../../../../reference-pics/GlobalElectronics_fromss.webp)
A key aspect of design projects stored in an Altium 365 Workspace is the ability to create and share a release *Build Package* with others. When shared directly with your manufacturer, it can then be thought of as a *Manufacturing Package* , since it is the package that the manufacturer can browse, download and use to fabricate and assemble the board.
Supporting the ability to share such a package with others, and with your manufacturer (who is typically outside of your organization), the Altium 365 Platform provides a dedicated *Manufacturing Package Viewer* – an element of the platform's *Global Sharing* support – which allows others to view a manufacturing package from any web browser – anywhere in the world – but outside of your Workspace, so that your designs themselves, and other valuable IP, are kept off limits.
Each shared user will receive an email invite with a link to view a manufacturing package through the *Manufacturing Package Viewer* . Shared manufacturing packages are presented on the **Shared with Me** page of the browser-based Altium 365 Platform Interface.
The *Manufacturing Package Viewer* itself allows key stakeholders – and primarily the manufacturing personnel – to see a summary overview of the design, with key board data, along with the ability to browse the structure of the source, fabrication and assembly data (and to download any individual file thereof as needed). Fabrication, Assembly and BOM data sub-pages of the viewer are also provided, with the Fabrication page presenting a Gerber Viewer and allowing for comments to be added by all users whom the package has been shared with.
Ultimately, the manufacturing personnel can download a Build Package of the release they have viewed – and from any page of the Viewer – with which to get that revision of the board physically realized.
A manufacturing package that has been shared with you can be accessed from the
Shared with Me
page. The person with whom you shared the manufacturing package will receive an email invite to access that package through Altium 365. Once they click the
button in the email they will be taken to the
Altium 365 Sign In
page (unless already signed in to the platform, or their AltiumLive account). Upon signing in, they will be taken to the
Manufacturing Package Viewer
, with the package loaded. If the person does not have an AltiumLive account, they will need to register for one first – a link is provided on the
Altium 365 Sign In
page.
Read about
Manufacturing Package Viewer
.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.