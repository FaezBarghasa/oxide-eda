# Linking to Supply Chain Data for Database and File-based Component Libraries

_Source: https://www.altium.com/documentation/altium-designer/components-libraries/linking-supply-chain-data-database-file-based_

Altium Designer facilitates the linking of your design components to real-world parts, enabling you to have access to live supplier data as you design. Through a direct connection to Altium's component data web services, you are able to search for manufacturer parts and select from the supported suppliers that offer those parts. This 'live' supplier data can then be integrated within the design process – at the library design level, during the design, and at design release time. In short, this feature allows supplier databases to be accessed from within Altium Designer by searching for and selecting manufacturer design components.
The linked part and supplier data will also be included or can be added at design release time in a Bill of Materials – especially useful from a project costing and procurement perspective.
Being able to link to Supplier data does *not* require you to be signed in to your Altium account. Manufacturer part and supplier searching are conducted through Altium's web services. However, when displaying pricing information in alternate currencies, exchange rates for currency conversion are refreshed daily, provided you *are* signed in to your account.
This document takes a look at linking to supplier data for component management methodologies that utilize SchLib, DbLib, or SVNDbLib as their 'backbone' for component storage. If you are using a connected Workspace – and [Workspace Components](/documentation/altium-designer/components-libraries#WSL) – a similar, yet distinctly separate and more powerful link between design component and supply chain is realized through the notion of Part Choices. When the **Custom Parts Provider Synchronization** feature is enabled in Altium Designer (refer to the *Installing & Managing* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/installing-develop#changing_installed_core_functionality_after_installation) , [Altium Designer Agile](/documentation/altium-designer/installation-management/installing-agile#changing_installed_core_functionality_after_installation) , [Altium Designer](/documentation/altium-designer/installation-management/installing#changing_installed_core_functionality_after_installation) ) for more information about changing installed core functionality), a connected Workspace provides an interface to any parts database connection that has been set up in the Workspace, such as a link to a company’s own internal parts database (directly, or via an ODBC or OLE-DB interface). You need to be connected to the Workspace to access this component data. As such, it is not functionality available to or concerned with the ability to link to Supplier data for file-based component management methodologies.
See [Part Source Configuration](/documentation/enterprise-server/part-source-configuration) for more information on the centralized configuration of Suppliers as part of an Altium On-Prem Enterprise Server installation, including setting up an interface to a parts database.
## Supplier Preferences
The [Data Management – Parts Providers page](/documentation/altium-designer/preferences/data-management#parts_providers) of the *Preferences* dialog is command-central for configuring which Suppliers will be available when searching for parts data, along with other options relating to linking to Supplier data.
![Configure options relating to the feature to link to Supplier data, as part of your Altium Designer preferences.](../../../reference-pics/DataMgt_PartsProviders_AD26.webp?s29312d1758879895773)
Configure options relating to the feature to link to Supplier data, as part of your Altium Designer preferences.
Use the **Altium Parts Options** section of the page to configure the service to suit your needs.
Options include the following:
**Location** – enable which geographical regions the parts service will collate parts data from. While many suppliers are multi-regional, if a part is uniquely available in a specific location, it will only be listed if that region is enabled. Drag and drop location entries in the list to set their ordered priority of use.
**Currency** – enable which international currencies will be available for selection when searching for parts and examining results. Drag and drop currency icons in the list to set their ordered priority of use.
**Supplier** – enable which Suppliers to include when performing a supplier data search. Only part results from those Suppliers will be returned. By including more Suppliers for use with the feature, you are able to compare and shop for the best deals on the components required by your design. A Supplier associated with a ![](../../../reference-pics/AD-Ico_SupplierVerified.webp?VersionId=kBpryFvACV0Zk_KmfumH3fm1WKWm3Iif) symbol in the **Verified** column indicates that the Altium Parts Provider receives data directly from that supplier.
Note that if you are signed in to a server, the **Altium Parts Options** region becomes read-only and adopts those settings defined by the server. This is indicated by the presence of the ![](../../../reference-pics/AD-Ico_ServerManagedPreferences.webp?VersionId=iD4CoMR2Dru3oXdNAH2B8BIBb5vC.s4x) icon next to the page name in the navigation tree.
## Searching for Component Supplier Data
The primary interface to available manufacturer parts and their associated live supplier data is the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) . Featuring sophisticated part search and location features based on categories and parametric filtering, the panel also functions as a direct portal to real-world parts offered by the various Suppliers you have enabled for the feature. Access this panel by selecting select **View » Panels » Manufacturer Part Search** from the main menu, or the **Manufacturer Part Search** option from the ![](../../../reference-pics/AD-But_Panels.webp) button menu at the lower right of the main screen.
[![Search for real-world Supplier items through the Manufacturer Part Search panel.](../../../reference-pics/AD-Pnl_PartSearch-SupplierLinks_AD22.webp?VersionId=7lRqERztzOEJJTrbn0y.NkN7_oKzZEaM)](../../../reference-pics/AD-Pnl_PartSearch-SupplierLinks_AD22.webp?VersionId=7lRqERztzOEJJTrbn0y.NkN7_oKzZEaM) Search for real-world Supplier items through the *Manufacturer Part Search* panel.
As illustrated, the panel is essentially divided into three functional sections:
Component Search, Type and Filtering:
 
 
I
n
 
t
h
e
 
u
p
p
e
r
 
S
e
a
r
c
h
 
f
i
e
l
d
,
 
e
n
t
e
r
 
o
n
e
 
o
r
 
m
o
r
e
 
k
e
y
w
o
r
d
s
 
t
h
a
t
 
r
e
l
a
t
e
 
t
o
 
t
h
e
 
c
o
m
p
o
n
e
n
t
 
p
a
r
t
.
 
T
h
e
 
r
e
t
u
r
n
e
d
 
r
e
s
u
l
t
s
 
i
n
c
l
u
d
e
 
S
u
p
p
l
i
e
r
 
L
i
n
k
s
 
f
o
r
 
e
a
c
h
 
l
i
s
t
e
d
 
m
a
n
u
f
a
c
t
u
r
e
r
 
p
a
r
t
.
 
 
U
s
e
 
t
h
e
 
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
 
d
r
o
p
-
d
o
w
n
 
l
i
s
t
 
(
 
!
[
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
4
5
7
4
/
A
D
-
M
e
n
u
_
C
a
t
e
g
o
r
y
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
p
9
p
x
N
0
3
u
q
j
Q
3
m
U
1
q
y
B
9
a
D
Z
Z
M
M
g
n
P
j
S
L
s
)
 
)
 
t
o
 
c
o
n
s
t
r
a
i
n
 
t
h
e
 
r
e
s
u
l
t
s
 
t
o
 
t
h
e
 
s
e
l
e
c
t
e
d
 
t
y
p
e
 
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
.
 
 
C
h
e
c
k
 
r
e
l
e
v
a
n
t
 
p
a
r
a
m
e
t
e
r
 
o
p
t
i
o
n
s
 
i
n
 
t
h
e
 
F
i
l
t
e
r
s
 
p
a
n
e
 
o
n
 
t
h
e
 
l
e
f
t
 
(
e
n
a
b
l
e
d
 
w
i
t
h
 
t
h
e
 
i
c
o
n
)
 
t
o
 
f
i
l
t
e
r
 
t
h
e
 
r
e
s
u
l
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
 
t
h
a
t
 
c
o
m
p
l
y
 
w
i
t
h
 
t
h
o
s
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
 
v
a
l
u
e
s
.
All of the above functions may be used in concert to quickly and accurately zero in on the required component parts, and by association, the live Supplier data available for those parts.
Search Results:
 
 
T
h
i
s
 
c
e
n
t
r
a
l
 
r
e
g
i
o
n
 
o
f
 
t
h
e
 
p
a
n
e
l
 
p
o
p
u
l
a
t
e
s
 
w
i
t
h
 
a
l
l
 
m
a
n
u
f
a
c
t
u
r
e
r
 
p
a
r
t
s
 
t
h
a
t
 
m
a
t
c
h
 
t
h
e
 
c
u
r
r
e
n
t
 
s
e
a
r
c
h
,
 
c
a
t
e
g
o
r
y
 
a
n
d
 
f
i
l
t
e
r
 
c
r
i
t
e
r
i
a
.
 
T
h
e
 
S
u
p
p
l
y
 
I
n
f
o
 
c
o
l
u
m
n
 
p
r
o
v
i
d
e
s
 
a
 
s
u
m
m
a
r
y
 
o
f
 
t
h
e
 
s
u
p
p
l
y
 
d
a
t
a
 
f
o
r
 
e
a
c
h
 
e
n
t
r
y
,
 
b
a
s
e
d
 
o
n
 
i
t
s
 
u
n
i
t
 
P
r
i
c
e
,
 
m
i
n
i
m
u
m
 
o
r
d
e
r
 
q
u
a
n
t
i
t
y
 
(
M
O
Q
)
 
a
n
d
 
a
v
a
i
l
a
b
l
e
 
s
u
p
p
l
y
 
S
t
o
c
k
 
f
o
r
 
t
h
e
 
m
o
s
t
 
s
u
i
t
a
b
l
e
 
v
e
n
d
o
r
.
 
T
h
e
 
c
o
l
o
r
 
s
t
r
i
p
 
a
s
s
o
c
i
a
t
e
d
 
w
i
t
h
 
e
a
c
h
 
m
a
n
u
f
a
c
t
u
r
e
r
 
p
a
r
t
 
p
r
o
v
i
d
e
s
 
a
 
q
u
i
c
k
 
e
s
t
i
m
a
t
e
 
o
f
 
i
t
s
 
L
i
f
e
c
y
c
l
e
 
s
t
a
t
u
s
 
–
 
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
 
g
r
e
e
n
 
i
n
d
i
c
a
t
e
s
 
t
h
a
t
 
t
h
e
 
p
a
r
t
 
i
s
 
s
u
i
t
a
b
l
e
 
f
o
r
 
v
o
l
u
m
e
 
p
r
o
d
u
c
t
i
o
n
,
 
w
h
e
r
e
a
s
 
a
 
r
e
d
 
s
t
r
i
p
 
f
l
a
g
s
 
a
 
p
a
r
t
 
c
o
n
s
i
d
e
r
e
d
 
a
s
 
o
b
s
o
l
e
t
e
.
 
 
A
 
s
e
l
e
c
t
e
d
 
p
a
r
t
 
e
n
t
r
y
 
i
n
c
l
u
d
e
s
 
s
u
p
p
l
i
e
r
 
d
a
t
a
 
l
i
n
k
 
i
n
 
t
h
e
 
M
a
n
u
f
a
c
t
u
r
e
r
 
P
a
r
t
 
c
o
l
u
m
n
 
(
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
 
9
 
S
P
N
s
 
)
 
t
h
a
t
 
o
p
e
n
s
 
a
 
h
o
r
i
z
o
n
t
a
l
 
l
i
s
t
 
o
f
 
s
u
p
p
l
i
e
r
 
c
h
o
i
c
e
 
T
i
l
e
s
 
f
o
r
 
t
h
a
t
 
m
a
n
u
f
a
c
t
u
r
e
r
 
p
a
r
t
.
 
E
a
c
h
 
T
i
l
e
 
i
n
 
t
h
a
t
 
l
i
s
t
 
a
p
p
l
i
e
s
 
t
o
 
a
 
p
a
r
t
i
c
u
l
a
r
 
v
e
n
d
o
r
 
a
n
d
 
p
r
o
v
i
d
e
s
 
a
 
s
n
a
p
s
h
o
t
 
o
f
 
t
h
e
 
c
u
r
r
e
n
t
 
(
l
i
v
e
)
 
s
t
o
c
k
 
l
e
v
e
l
,
 
p
r
i
c
i
n
g
 
a
n
d
 
s
u
p
p
l
i
e
r
 
p
a
r
t
 
n
u
m
b
e
r
.
 
S
e
e
 
L
i
n
k
i
n
g
 
t
o
 
a
 
S
u
p
p
l
i
e
r
 
I
t
e
m
 
b
e
l
o
w
 
f
o
r
 
i
n
f
o
r
m
a
t
i
o
n
 
o
n
 
h
o
w
 
t
h
e
s
e
 
a
r
e
 
a
p
p
l
i
e
d
 
t
o
 
d
e
s
i
g
n
 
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
.
 
 
T
h
e
 
p
a
n
e
l
'
s
 
O
p
t
i
o
n
 
s
e
t
t
i
n
g
s
,
 
a
v
a
i
l
a
b
l
e
 
f
r
o
m
 
t
h
e
 
b
u
t
t
o
n
 
a
t
 
t
h
e
 
t
o
p
-
r
i
g
h
t
 
o
f
 
t
h
e
 
p
a
n
e
l
,
 
c
o
n
f
i
g
u
r
e
 
h
o
w
 
t
h
e
 
s
e
a
r
c
h
 
r
e
s
u
l
t
s
 
d
a
t
a
 
a
r
e
 
d
i
s
p
l
a
y
e
d
:
 
 
 
 
*
*
C
u
r
r
e
n
c
y
*
*
 
m
e
n
u
 
–
 
T
h
e
 
c
u
r
r
e
n
c
y
 
u
s
e
d
 
i
n
 
t
h
e
 
p
a
n
e
l
'
s
 
p
r
i
c
i
n
g
 
i
n
f
o
r
m
a
t
i
o
n
 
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
 
t
h
e
 
c
u
r
r
e
n
c
y
 
p
r
i
o
r
i
t
y
 
s
e
t
t
i
n
g
 
i
n
 
t
h
e
 
[
D
a
t
a
 
M
a
n
a
g
e
m
e
n
t
 
–
 
P
a
r
t
s
 
P
r
o
v
i
d
e
r
s
 
p
a
g
e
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
p
r
e
f
e
r
e
n
c
e
s
/
d
a
t
a
-
m
a
n
a
g
e
m
e
n
t
#
p
a
r
t
s
_
p
r
o
v
i
d
e
r
s
)
 
.
 
T
o
 
q
u
i
c
k
l
y
 
c
h
a
n
g
e
 
t
h
e
 
p
a
n
e
l
'
s
 
c
u
r
r
e
n
t
 
s
e
t
t
i
n
g
,
 
s
e
l
e
c
t
 
a
 
d
i
f
f
e
r
e
n
t
 
c
u
r
r
e
n
c
y
 
f
r
o
m
 
t
h
i
s
 
d
r
o
p
-
d
o
w
n
 
m
e
n
u
.
 
 
 
 
*
*
E
x
c
l
u
d
e
 
I
n
v
a
l
i
d
 
S
P
N
s
*
*
 
o
p
t
i
o
n
 
–
 
E
n
a
b
l
e
 
t
h
i
s
 
o
p
t
i
o
n
 
t
o
 
r
e
m
o
v
e
 
t
h
e
 
s
u
p
p
l
i
e
r
 
d
a
t
a
 
l
i
n
k
 
i
n
 
t
h
e
 
*
*
M
a
n
u
f
a
c
t
u
r
e
r
 
P
a
r
t
*
*
 
c
o
l
u
m
n
 
f
o
r
 
e
n
t
r
i
e
s
 
w
h
e
r
e
 
t
h
e
 
s
u
p
p
l
i
e
r
 
d
a
t
a
 
f
o
r
 
t
h
a
t
 
p
a
r
t
 
i
s
 
u
n
s
u
i
t
a
b
l
e
 
f
o
r
 
u
s
e
 
(
i
n
v
a
l
i
d
)
 
–
 
s
u
c
h
 
a
s
 
w
h
e
n
 
P
r
i
c
i
n
g
 
o
r
 
S
t
o
c
k
 
i
n
f
o
r
m
a
t
i
o
n
 
i
s
 
n
o
t
 
a
v
a
i
l
a
b
l
e
.
 
 
 
 
P
a
r
t
 
P
r
o
v
i
d
e
r
s
 
P
r
e
f
e
r
e
n
c
e
s
 
l
i
n
k
 
–
 
P
r
o
v
i
d
e
s
 
d
i
r
e
c
t
 
a
c
c
e
s
s
 
t
o
 
t
h
e
 
[
D
a
t
a
 
M
a
n
a
g
e
m
e
n
t
 
–
 
P
a
r
t
s
 
P
r
o
v
i
d
e
r
s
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
p
r
e
f
e
r
e
n
c
e
s
/
d
a
t
a
-
m
a
n
a
g
e
m
e
n
t
#
p
a
r
t
s
_
p
r
o
v
i
d
e
r
s
)
 
*
P
r
e
f
e
r
e
n
c
e
s
*
 
p
a
g
e
.
 
O
n
l
y
 
t
h
o
s
e
 
S
u
p
p
l
i
e
r
s
 
t
h
a
t
 
a
r
e
 
e
n
a
b
l
e
d
 
o
n
 
t
h
e
 
p
r
e
f
e
r
e
n
c
e
s
 
p
a
g
e
 
w
i
l
l
 
b
e
 
i
n
c
l
u
d
e
d
 
i
n
 
t
h
e
 
l
i
s
t
 
o
f
 
s
u
p
p
l
i
e
r
s
/
v
e
n
d
o
r
s
 
f
o
r
 
a
 
m
a
n
u
f
a
c
t
u
r
e
r
 
p
a
r
t
.
Component Details:
 
 
T
h
e
 
p
a
n
e
l
'
s
 
D
e
t
a
i
l
s
 
p
a
n
e
 
(
o
p
e
n
e
d
 
w
i
t
h
 
t
h
e
 
b
u
t
t
o
n
 
a
t
 
t
h
e
 
t
o
p
 
r
i
g
h
t
)
 
s
h
o
w
s
 
a
l
l
 
a
v
a
i
l
a
b
l
e
 
d
a
t
a
 
f
o
r
 
t
h
e
 
s
e
l
e
c
t
e
d
 
c
o
m
p
o
n
e
n
t
,
 
i
n
c
l
u
d
i
n
g
 
i
t
s
 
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
,
 
m
o
d
e
l
s
,
 
d
a
t
a
s
h
e
e
t
s
,
 
a
n
d
 
l
i
n
k
s
 
t
o
 
w
e
b
-
b
a
s
e
d
 
s
u
p
p
l
i
e
r
 
i
n
f
o
r
m
a
t
i
o
n
.
 
 
T
h
e
 
p
a
n
e
 
a
l
s
o
 
i
n
c
l
u
d
e
s
 
d
o
w
n
l
o
a
d
 
o
p
t
i
o
n
s
 
t
o
 
v
i
e
w
/
s
a
v
e
 
t
h
e
 
m
a
n
u
f
a
c
t
u
r
e
r
 
p
a
r
t
 
s
p
e
c
i
f
i
c
a
t
i
o
n
s
 
(
 
!
[
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
4
5
7
4
/
A
D
-
B
u
t
_
D
a
t
a
s
h
e
e
t
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
7
k
s
m
M
1
.
H
b
c
Q
o
5
o
s
u
_
6
A
S
k
U
n
e
Q
5
P
c
8
i
X
5
)
 
)
 
,
 
o
r
 
t
o
 
l
o
c
a
l
l
y
 
s
a
v
e
 
t
h
e
 
c
o
m
p
o
n
e
n
t
 
i
t
s
e
l
f
 
(
 
!
[
]
(
h
t
t
p
s
:
/
/
f
i
l
e
s
.
d
o
c
.
a
l
t
i
u
m
.
c
o
m
/
s
i
t
e
s
/
d
e
f
a
u
l
t
/
f
i
l
e
s
/
w
i
k
i
_
a
t
t
a
c
h
m
e
n
t
s
/
3
2
4
5
7
4
/
B
t
n
_
M
P
S
_
S
a
v
e
_
A
D
2
2
.
w
e
b
p
?
V
e
r
s
i
o
n
I
d
=
l
t
P
m
A
N
V
C
U
H
C
h
K
p
A
_
4
Q
s
W
P
m
.
B
I
w
k
N
7
j
x
2
)
 
)
 
b
y
:
 
 
 
 
S
a
v
i
n
g
 
t
h
e
 
c
o
m
p
o
n
e
n
t
 
t
o
 
t
h
e
 
c
u
r
r
e
n
t
l
y
 
c
o
n
n
e
c
t
e
d
 
A
l
t
i
u
m
 
W
o
r
k
s
p
a
c
e
,
 
o
r
 
 
 
 
D
o
w
n
l
o
a
d
i
n
g
 
t
h
e
 
c
o
m
p
o
n
e
n
t
 
a
s
 
a
 
z
i
p
p
e
d
 
F
i
l
e
 
L
i
b
r
a
r
y
,
 
o
r
 
 
 
 
P
l
a
c
i
n
g
 
t
h
e
 
c
o
m
p
o
n
e
n
t
 
o
n
 
t
h
e
 
a
c
t
i
v
e
 
s
c
h
e
m
a
t
i
c
 
s
h
e
e
t
.
► See the [Manufacturer Part Search](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) page for detailed information on its features and application.
## Viewing and Editing Supplier Links
The Supplier Links currently defined for a library component, or placed component on a schematic sheet, can be viewed and edited using the *Supplier Links for* dialog. To access this dialog:
For a schematic library component – right-click anywhere within the design space and choose the Supplier Links command from the context menu.
For a Database library / SVN Database Library component – right-click on a component entry under the Table Browser tab of the relevant DbLib/SVNDbLib file and choose the Edit Supplier Links command from the context menu.
For a placed component on a schematic sheet – right-click on the component and choose the Supplier Links command from the context menu.
After launching the command, the *Supplier Links for* dialog will open. The dialog lists all of the currently defined links for the component. If multiple manufacturer parts are available - meaning there are multiple solutions - the solutions are automatically ranked from highest to lowest, based on the part's availability, price and manufacturer lifecycle state. The Manufacturer Part is shown on the left with the selected available supplier detailed on the right.
[![The Supplier Links for dialog](../../../reference-pics/SupplierLinksforLCD1.webp?VersionId=Iec4gmAp7o5mh98mLk_o0iEiWkVIQ39x)](../../../reference-pics/SupplierLinksforLCD1.webp?VersionId=Iec4gmAp7o5mh98mLk_o0iEiWkVIQ39x)
The *Supplier Links for* dialog
**Options and Controls of the Supplier Links for Dialog**
### Supplier Links
The main body of the dialog shows the supplier links for the currently selected components. Each supplier link consists of the manufacturer part (on the left hand side) and the chosen supplier of that part (on the right hand side). The following sections describe these regions.
#### Manufacturer Part
The Manufacturer Part on the left displays the Part's image, Manufacturer name, Manufacturer part number (linked to the part on the Manufacturer's website), and descripton. You may also click on ![](../../../reference-pics/DataSheet_Button.webp?VersionId=jccZIhNlXKe1jFbK6oN9SHqPRuchtpfT) to access the manufacturer's datasheet for that part.
The manufacturer part has an associated vertical colored bar that indicates its fundamental suitability for use, based on the Manufacturer Part's Lifecycle Status. Hover the cursor over the colored bar to see its Manufacturer Lifecycle state, where:
White/Gray = Unknown
Green = Volume Production
Red = Obsolete
Orange = Not Recommended for New Design
#### The Supplier
To the right of the Manufacturer Part is the selected supplier tile. This tile contains the following information relating to this specifically chosen supplier of the manufacturer part:
Colored tile banner showing the supplier name. The color reflects the risk associated with choosing that supplier. The risk can change at any time based on the availability and price data received from the Altium Parts Provider.
 
 
G
r
e
e
n
 
=
 
B
e
s
t
 
 
O
r
a
n
g
e
 
=
 
A
c
c
e
p
t
a
b
l
e
 
 
R
e
d
 
=
 
R
i
s
k
y
Supplier part number (linked to the part on the Supplier's website)
Last updated icon with details displayed in the tooltip, color indicates:
 
 
W
h
i
t
e
/
G
r
a
y
 
=
 
D
e
f
a
u
l
t
,
 
u
p
d
a
t
e
d
 
l
e
s
s
 
t
h
a
n
 
o
n
e
 
w
e
e
k
 
a
g
o
 
 
O
r
a
n
g
e
 
=
 
1
 
w
e
e
k
 
<
 
l
a
s
t
 
u
p
d
a
t
e
 
<
 
m
o
n
t
h
 
a
g
o
 
 
R
e
d
 
=
 
l
a
s
t
 
u
p
d
a
t
e
 
>
 
1
 
m
o
n
t
h
 
a
g
o
Country code for the Supplier location (ISO alpha 2); colored red if unknown.
Part source, details displayed in the tooltip.
Stock quantity; red if no stock available.
Unit price, red if no price available. Unit price includes currency icon, currency is determined by the location of the supplier.
Available price breaks, with Minimum Order Quantities (click on Show More to display additional available price breaks with Minimum Order Quantities).
Refer to the
Data Management - Parts Providers page
of the
Preferences
dialog for information regarding configuring the supplier information.
### Additional Controls
Click to open the Add Supplier Links dialog , which allows you to search for and add a new supplier link for the target component.
Click to remove a selected supplier link. Use Ctrl+Click to select and remove multiple supplier links.
All currently defined Supplier Links for a schematic library component also can be viewed and edited directly from the selected component's [Properties panel](/documentation/altium-designer/schematic/placed-components#part_properties) . The defined Supplier Links for the selected component are shown in the panel's **Part Choices** region. Detailed data for the selected Supplier Link is available via the clickable link in the Supplier Tile (as shown below), or by searching by that `Supplier Part Number 1` parameter value of that component, in the Manufacturer Part Search panel.
![](../../../reference-pics/Pnl_Properties_SchSupplierLink_Details_b_AD22.webp?VersionId=CLH2uuDm6DBUskhBSZNz0ySu_MwezeZ4)
To add an additional Supplier Link, click the ![](../../../reference-pics/Btn_EditSupplierLinks.webp?VersionId=Z4tDYC93vpl3a6LTvZREvd3vYM8tPDbw) button at the bottom of the **Part Choices** region. The *Supplier Links for* dialog will open, click the ![](../../../reference-pics/Btn_Add.webp?VersionId=naWpUH8bF54dBZcmk_YFwZwkDxxCWGHu) button to open the *Add Supplier Links* dialog, which can be used to search for and add additional links to the required item. Use the ![](../../../reference-pics/Btn_Delete.webp?VersionId=KdtF_hxC9kd2v46rxbQWiq1mabHRKkgL) button in the *Add Supplier Links* dialog to remove the selected Supplier Link from the library component.
The *Add Supplier Links* dialog offers a search feature based on categories and parametric filtering similar to the [Manufacturer Part Search](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) panel. Refer to that page for more detail.
![](../../../reference-pics/AddSupplierLinks_Dialog_SPN.webp?VersionId=mL1ic.aQm6jsa9b_pUJkdYer7Hs33AiM)
**Options and Controls of the Add Supplier Links Dialog**
Search - enter the desired search terms in the text box and press Enter . The Manufacturer Part results will be listed in the main region of the dialog.
Main Results Listing - this shows the resulting Manufacturer Parts returned based on the search criteria entered. For each manufacturer part, the Description , Category , and Supply Info are listed by default. Additional parametric information can be displayed by right-clicking on a column header and choosing the Select Columns command from the context menu. This provides access to the Select Columns dialog.
For each manufacturer part, the suppliers that vend that part can be accessed by clicking on the SPNs (Supplier Part Numbers) drop-down. Each SPN Tile includes a colored banner, which indicates the risk associated with choosing that SPN. The order of the SPN Tiles can change based on the availability and the price data from the Altium Parts Provider. An SPN Tile contains the following information:
![](../../../reference-pics/SpnTile_AD19_1.webp?VersionId=T1_9f4E4TsyOWC5WKVAWCpeRmTAtH1Zm)
1. Tile banner, including supplier name, where the banner color indicates:
  Green = Best
  Orange = Acceptable
  Red = Risky
2. Supplier part number (linked to the part on the Supplier's website)
3. Country code for the Supplier location (ISO alpha 2).
4. Source of the part information (hover for details). Color indicates:
  Gray = Default, updated less than one week ago
  Orange = 1 week < last update < month ago
  Red = last update > 1 month ago
5. Stock, red if available stock < order quantity
6. Unit price: red if no price available or price = 0 (currency is set by clicking the ![](../../../reference-pics/Btn_Gear.webp?VersionId=5mKOMNGuC_LDZDfEScQKZRPA1th.b.se) button in the dialog)
7. Packaging of supplied parts; hover for details.
8. Available price breaks, with Minimum Order Quantities
For the dialog's **OK** button to become available, you must select an **SPN** for the desired Manufacturer Part **.**
Component entries listed with an associated green
icon have symbols and footprints and are therefore ready to be placed in a design. To restrict the listing to those components that have associated model data, select the
Yes
option for the
Has Model
parameter in the
Filters
pane (accessed by clicking the
button at the top left of the dialog).
Many suppliers offer discounts for bulk orders. Click the **Show more** link in the SPN Tile to view different unit prices based on the quantity ordered from the supplier. (You can then click the **Show less** link to collapse the bulk quantity price list.)
### Tailoring the Search Process – Suggested Keywords
Where the Add Supplier Links dialog is used for locating and selecting suitable component supplier data, the software automatically performs a manufacturer part search based on parameter data extracted from the target component. The search entry used by the software is defined in the **Suggested Keywords** region on the [Data Management – Parts Providers page](/documentation/altium-designer/preferences/data-management#parts_providers) of the *Preferences* dialog, which allows the applied search expression to be configured to suit your component library structure. You have full control over which parameters of parts are used as search keywords, and in what order.
![Default suggested keywords that are used when automatically searching for parts in Supplier databases.](../../../reference-pics/Prefs_PartProvidersKeywords_AD26.webp?s22460d1758880284593) Default suggested keywords that are used when automatically searching for parts in Supplier databases.
In the dialog's **Suggested Keywords** region, default priority assignments (with the highest priority at the top of the list) mean that, by default, the `Comment` value will be used as the search criteria first. If the source component has no comment, then the next attempt uses its `Description` value. If this is also blank, the component's `Name` will be used.
You can include your own keyword parameters as required by clicking the **Add** button. This will add a new parameter entry (with default name `Parameter Name` ) to the bottom of the list (and therefore assigning it the lowest priority), with the new parameter automatically focused and ready for a name change. To modify the name of an existing parameter, click once on its name field to focus it, then enter the new name as required. Alternatively, select a parameter by clicking on its associated priority field, then click the **Edit** button.
Click anywhere on the
Priority
column to effect the name change. You can also press
Enter
, but be aware that this will commit the change and close the
Preferences
dialog.
Use the **Move Up** or **Move Down** buttons to shift the currently selected parameter up or down in the list respectively – increasing, or decreasing its assigned **Priority** accordingly.
![An example user-defined suggested keyword parameter, added and given the top priority.](../../../reference-pics/Prefs_SearchKeywords_AD26.webp?s4632d1758880397981) An example user-defined suggested keyword parameter, added and given the top priority.
While the default parameters can be edited, or indeed removed, they can be restored from the drop-down listing associated with a parameter entry.
### Quantity and Pricing
Suppliers will typically have different pricing based on the quantity of an item to be purchased from them. The quantity levels required to access increasingly reduced unit price points differ not only between different suppliers but also from item to item for the same supplier. When selecting Manufacturer part Supplier data in the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) , a summary of this information is available in a part Supplier Tile by selecting the **Show more** link. This allows you to make an informed pricing (and stock) decision when choosing a Supplier Link, based on the current data.
![](../../../reference-pics/AD_Pnl_PartSearchSupplier-PricingQuantity.webp?VersionId=fPjd3gatBo7YpWOLXGueZ7_wHUqwCTfP)
Supplier prices and stock levels vary. Bear in mind that there is a delay in updating the information from Suppliers into the database of the aggregator service delivered by the *Altium Parts Provider* . Hover the mouse over the ![](../../../reference-pics/AD-Ico_UpdateInfo.webp?VersionId=IHF.xKcdM1eFQKUc6g1zBhyOwBe8k6Cf) symbol in a Supplier Tile to see when the information was last updated.
![](../../../reference-pics/AD_Pnl_PartSearchSupplier-PricingUpdateInfo.webp?VersionId=NFpMT2yyw4u36wUw1xMFYsLvElqYC8DQ)
Supplier links added to a library component also offer detailed pricing-quantity information in the **Part Choices** region of the *Properties* panel, for the currently selected library component.
![Example of displayed Unit Price based on the specified Order Quantity when ordering 100 units reduces the price from 0.1USD to 0.018USD per capacitor.](../../../reference-pics/Pnl_Props_SCHlibrary-SupplierLinkPricing_AD22.webp?VersionId=kfHYb76YMAqfVHNjx.D3vsDCbUhg6mxC) Example of displayed **Unit Price** based on the specified **Order Quantity** when ordering 100 units reduces the price from 0.1USD to 0.018USD per capacitor.
### Currency Conversion
Different Suppliers operate in different, often multiple, regions of the world and as such, it is common to see product pricing reported in different currencies. Altium Designer provides the capability to convert the display of such pricing information into one of a number of supported currencies.
To quickly display all pricing information in a single currency in the [Manufacturer Part Search](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) panel, select the required currency from the **Currency** drop-down menu available from the panel's ![](../../../reference-pics/AD-But_Options.webp?VersionId=D7MYCYf6a.rikdXFTzpMt0UQmEP1Qa0d) button. To have pricing displayed in the default currency used by a Supplier, choose the menu's **None** entry.
![](../../../reference-pics/AD-Pnl_PartSearch-Currency1.webp?VersionId=dBNzIib_jHr1Vclv9NAcfiMZrZl_Uilo)
Currency conversion is performed using applicable exchange rates. These rates are updated on a daily basis (every 24hrs), but you need to be signed in to your Altium account for the current conversion rates to be applied.
To set the currency usage preferences in Altium Designer, enable/disable currencies and set their priority on the [Data Management – Parts Providers page](/documentation/altium-designer/preferences/data-management#parts_providers) of the *Preferences* dialog.
► See Supplier Preferences above for more information.
## Importing Specific Parameters
Specified manufacturer/supplier Parameters can be imported from the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) to a library or placed component using the **Add Parameter(s) To** command, which is available from the panel's **Details** pane – opened from the ![](../../../reference-pics/AD-But_Info-Details.webp) button.
To do so, select a Manufacturer part or one of its Supplier sub-entries in the panel's search results list, and then the desired Parameter entries in the panel's **Details** pane. Right-click on a selected (highlighted) Parameter entry, and choose the **Add Parameter(s) To** command option to propagate the parameters to the target component.
For a library component, the target is the entry selected in the [SCH Library panel](/documentation/altium-designer/components-libraries/file-based-libraries/schematic#sch_library_panel) or (for a database library) the DBLib **Table Browser** .
For placed component, the target is selected in the Schematic Editor using cursor crosshairs.
[![](../../../reference-pics/AD-Pnl_PartSearch-ImportSpecificParams1.webp?VersionId=izNmeUrBbu4Ll0CXyhd7K1_RAtoWLOk8)](../../../reference-pics/AD-Pnl_PartSearch-ImportSpecificParams1.webp?VersionId=izNmeUrBbu4Ll0CXyhd7K1_RAtoWLOk8)
Notable points regarding the propagation of parameter-value pairs are:
If the parameter already exists in the target component, its value will be updated – see `Voltage Rating` in the above example images.
If the parameter does not already exist, the imported parameter-value pair will be added to the target component – `Tolerance` and `Material` in the above image.
The process will comply with the settings in the **Parameter Import Options** region of the [Data Management – Parts Providers](/documentation/altium-designer/preferences/data-management#parts_providers) page of the *Preferences* dialog. For example, if `Capacitance` is mapped to `Value` , then the latter parameter will be added as a capacitance value to the target component – `Value 1nF` .
Supplier parameters, such as `Stock` and `Pricing` , are available in the **Details** pane of the *Manufacturer Part Search* panel only when a Supplier Tile (rather than the Manufacturer part) is selected as the source.
In the same way as other parameters, added Supplier data will *update* existing Supplier parameters in the target component. The supplier data suffix remains at `1` and subsequent additions do not increment the suffix value.
## Including Supplier Data in a Bill of Materials
Supplier data links added to components in a design, or the links inherent in a component placed from a library, are saved with the design and available for inclusion in a **Bill of Materials (BOM)** .
### BOM Report
At the simplest level, component supplier links are available in a BOM Report generated from the project source. Select **Reports » Bill of Materials** to open the [Bill of Materials for Project dialog](/documentation/altium-designer/preparing-for-manufacture/output-jobs/bom-report-manager#creating_a_bom) , which can be configured for your needs and generated in a variety of formats (Excel, PDF, HTML, etc.). The BOM Report is also available for inclusion as a [Report Output](/documentation/altium-designer/preparing-for-manufacture/output-jobs/bom-report-manager#generating-the-bom-from-an-output-job) in a project [Output Job](/documentation/altium-designer/preparing-for-manufacture/output-jobs) .
► See [BOM Configuration in the Report Manager](/documentation/altium-designer/preparing-for-manufacture/output-jobs/bom-report-manager) for detailed information.
![A simple BOM Report will show supplier data parameters for components that include Supplier Links.](../../../reference-pics/Dlg_BomReport_AD22.webp?VersionId=lAHquBZU5cgh0GNI2eLoEVSxwxarwwoR) A simple BOM Report will show supplier data parameters for components that include Supplier Links.
A BOM Report will extract Supplier Links data from an ActiveBOM document (see below) if one exists in the project, rather than from the project design documents.
### ActiveBOM Document
The far more advanced, and recommended, approach to managing manufacturer and supplier links in a project Bill of Materials is to include an **ActiveBOM** document in your project – **File » New » ActiveBOM Document** . Note that the full benefits of this approach are realized when using [Workspace Library Components](/documentation/altium-designer/components-libraries#WSL) .
► See [BOM Management with ActiveBOM](/documentation/altium-designer/activebom) for detailed information.
ActiveBOM uses component data *Solutions* to add a comprehensive set of live parts information, such as manufacturer part details (including Lifecycle status), supplier pricing and stock level.
Existing component Supplier Links, previously added at the library or schematic document level, are automatically converted to ActiveBOM Solutions. Note that these will continue to only displayed the single supplier added when you defined the Supplier Link, even though that manufacturer part may be available from multiple suppliers.
[![](../../../reference-pics/AD-ActiveBOM_SupplierLinks.webp?VersionId=zMbdktqMAM3TG3HRCpPBAowux1y019Rx)](../../../reference-pics/AD-ActiveBOM_SupplierLinks.webp?VersionId=zMbdktqMAM3TG3HRCpPBAowux1y019Rx)
The next step up from BOM Solutions derived from existing Supplier Links added to the components in the library or on the schematic, is to add new component Solutions within the ActiveBOM interface.
ActiveBOM's native, manufacturer-centric Solutions provide advanced data mapping between the design component and the manufacturer part, and *all of the approved Suppliers* of that part. The real-time Solution data is available right through the design process and becomes the source for all BOM-type outputs.
Not only can you have multiple suppliers of a specific manufacturer part associated to your design component (Solution), you can also associate multiple manufacturer parts to that Solution. If the *DesignPart - ManufacturerPart* association is stored as part of the design component in your Workspace the approach is referred to as *Part Choices* , if the association is stored in the ActiveBOM document (BomDoc) it is referred to as *Manufacturer Links* .
This powerful approach means that the design component does not need to store any information about suppliers or supplier part numbers.
► Learn more about [Adding Supply Chain Information to a Component in Altium Designer](/documentation/altium-designer/components-libraries/adding-supply-chain-information-component) .
If your design does not use Workspace components, use the **Create/Edit Manufacturer Links** option from the ![](../../../reference-pics/AD-But_AddSolution.webp?VersionId=Dn2j5u35hEZs3_LikiRdMMgBO0iOMf.U) button menu to add an ActiveBOM Solution to the currently selected component entry. Select the ![](../../../reference-pics/AD-But_Add.webp?VersionId=PV8u_HTUTCSiYZm3HIWDmNQYKDoPIJvk) button in the following *Edit Manufacturer Links* dialog, and then a suitable manufacturer component entry in the *Add Part Choices* dialog. When confirmed ( **OK** ), this part link is added as a new entry in the *Edit Manufacturer Links* dialog.
[![](../../../reference-pics/AD-ActiveBOM_AddSolution.webp?VersionId=Lc_QjVvM4wSJfjCpweDo73rNEbo9AOOD)](../../../reference-pics/AD-ActiveBOM_AddSolution.webp?VersionId=Lc_QjVvM4wSJfjCpweDo73rNEbo9AOOD)
After confirming the addition in the dialog ( ![](../../../reference-pics/AD-But_OK.webp?VersionId=JkzN_8jhdVsF4ngqr.gPFEIHvWLhl4nh) ) the ActiveBOM Solution is added to the BOM component entry. Note that the Solution, in this case, includes the full list of Supplier options, where the selected option (colored green) is designated as the 'Best' Supplier Solution for the manufacturer part.
[![](../../../reference-pics/AD-ActiveBOM_NewSolution.webp?VersionId=Ru87jjcteiIMLBIUqxMqbgpR9wEMHRg7)](../../../reference-pics/AD-ActiveBOM_NewSolution.webp?VersionId=Ru87jjcteiIMLBIUqxMqbgpR9wEMHRg7)
Use the associated [Properties panel](/documentation/altium-designer/activebom#properties_panel) to configure the ActiveBOM features, such as the applied Currency, Manufacturer link data source, visible data columns, BOM Item groupings, BOM check warnings, etc.
![](../../../reference-pics/AD-Pnl_PropertiesBOM.webp?VersionId=m_62X3HIpUHicUSZLQucIwdvu3VolDSq)
► See [BOM Management with ActiveBOM](/documentation/altium-designer/activebom) for more information.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.