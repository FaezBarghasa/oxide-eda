# BOM CoDesign

_Source: https://www.altium.com/documentation/altium-designer/activebom/bom-codesign_

The BOM CoDesign functionality is available when the `BOM.CoDesign` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
The BOM CoDesign functionality facilitates collaborative BOM design between the ECAD and Procurement domains. This functionality enables the designer and procurement expert to interact using the notion of *Related BOM* snapshots created with [BOM Portal](/documentation/altium-365/bom-portal) . BOM CoDesign allows you to easily see a summary of differences between the design’s live WIP BOM and a selected procurement BOM and analyze them in detail. You have full control over whether to apply a change (where applicable), per detected difference, to the ActiveBOM document.
[![](../../../reference-pics/BOMCoDesign_Ex_AD25_1.webp?s57676d1732271378250)](../../../reference-pics/BOMCoDesign_Ex_AD25_1.webp?s57676d1732271378250)
The BOM CoDesign functionality is accessed from the **Related BOMs** tab of the *Properties* panel for an Altium 365 Workspace project's ActiveBOM document. The **Related BOMs** region at the top of the panel lists the Managed BOMs related to the project. Expand an entry of a related BOM to see its releases.
Each related BOM entry is listed with respect to its name, details (Managed BOM's description), and last modified date.
Each related BOM release entry is listed with respect to its lifecycle state (indicated by the color icon), revision ID, details (release notes for the release), and last modified date.
![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatesBOMs_List_AD25_1.webp?s9048d1732272892458)
Select an entry of a related BOM or one of its releases in the **Related BOMs** list to see its details in the lower part of the panel.
When a related BOM entry is selected, its name will be presented at the top of the region. Click it to open the corresponding Managed BOM in the Altium 365 Workspace browser interface. Also, the **Details** region will be presented to show the Managed BOM's description ( ![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatesBOMs_BOMDetails_AD25_1.webp?s15428d1732274871218) ).
When a related BOM release entry is selected, the name of its parent BOM, the revision ID of the release, and the lifecycle state indicated by its icon and name will be presented at the top of the region. Click the revision ID to open this release in the Altium 365 Workspace browser interface. Also, the **Details** region will be presented to show the release note ( ![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatesBOMs_ReleaseDetails_AD25_1.webp?s14596d1732274922075) ).
Click the ![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatesBOMs_Btn_Refresh_AD24_9.webp) button at the bottom of the list to refresh the list and the details with the changes applied to the currently selected Managed BOM and/or the design's live BOM.
When an entry of a related BOM or one of its releases is selected in the **Related BOMs** list and issues are detected in BOM line items of this BOM/release, an icon will be shown at the top of the details region. This icon reflects the overall state of BOM health. If there are issues of the **Error** or **Fatal Error** report level, the ![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatedBOMs_Icn_Error_AD24_9.webp) icon will show. If there are issues of the **Warning** report level only, the ![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatedBOMs_Icn_Warning_AD24_9.webp) icon will show. Corresponding icons are also shown next to the affected enties in the **Differences** region. Hover the cursor over an icon to show details in the tooltip ( ![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatedBOMs_BOMHealth_IconTooltip_AD25_3.webp?s21262d1737543577975) ). Note that these checks are synchronized with BOM check report modes configured for the corresponding Managed BOM. Learn more about configuring [BOM Checks in the BOM Portal](/documentation/altium-365/bom-portal#bom-checks) .
Saving the project back to the Workspace will invoke a Managed BOM update notification when it is next opened in the BOM Portal. From there, you can update the Managed BOM and also perform a compare. Refer to the [BOM Portal](/documentation/altium-365/bom-portal#update_project_bom) page to learn more about updating a project BOM.
## Analyzing Differences
Select an entry of a related BOM or one of its releases in the **Related BOMs** list to analyze differences between that BOM/release and the design’s live WIP BOM (ActiveBOM). The summary of differences is presented in the **Differences** region and includes lists of **Added** , **Modified** , and **Removed** BOM entries. Expand an entry to see details on a particular difference and access applicable actions.
You can exclude supplier-related data ( **Supplier** and **Supplier Part Number** parameters) from comparison. This feature is available when the `BOM.CoDesign.Comparison.IncludeSupplierData` option is disabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
Click the ![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatesBOMs_Btn_DotDotDot_AD24_9.webp) button to access available additional actions that allow you to access tools for further analysis:
**Compare MPN** – if a different manufacturer part number has been chosen for a BOM line item in the related BOM or if an alternative part is suggested to be added, select to open the *Manufacturer Part Search* panel where the current and suggested parts are selected for comparison ( ![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatedBOMs_CompareMPN_DifferentMPN_AD25_3.webp?s37528d1737535256010) ). Learn more about the panel's [Part Compare Feature](/documentation/altium-designer/components-libraries/searching-manufacturer-parts#part_compare_feature) .
**Explore Component** :
 
 
I
f
 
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
 
s
u
p
p
l
i
e
r
 
p
u
r
c
h
a
s
i
n
g
 
s
o
l
u
t
i
o
n
 
h
a
s
 
b
e
e
n
 
c
h
o
s
e
n
 
f
o
r
 
a
 
B
O
M
 
l
i
n
e
 
i
t
e
m
 
i
n
 
t
h
e
 
r
e
l
a
t
e
d
 
B
O
M
 
(
a
n
d
 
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
 
n
u
m
b
e
r
 
h
a
s
 
n
o
t
 
b
e
e
n
 
c
h
a
n
g
e
d
)
,
 
s
e
l
e
c
t
 
t
o
 
o
p
e
n
 
t
h
e
 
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
 
S
e
a
r
c
h
*
 
p
a
n
e
l
,
 
w
h
e
r
e
 
a
 
s
e
a
r
c
h
 
b
y
 
t
h
e
 
s
u
g
g
e
s
t
e
d
 
p
a
r
t
'
s
 
S
P
N
 
i
s
 
p
e
r
f
o
r
m
e
d
 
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
3
1
7
2
/
A
c
t
i
v
e
B
O
M
_
P
n
l
_
P
r
o
p
e
r
t
i
e
s
_
R
e
l
a
t
e
d
B
O
M
s
_
E
x
p
l
o
r
e
C
o
m
p
o
n
e
n
t
_
D
i
f
f
e
r
e
n
t
S
P
N
_
A
D
2
5
_
3
.
w
e
b
p
?
s
3
3
3
8
8
d
1
7
3
7
5
3
5
8
3
6
8
6
1
)
 
)
.
 
 
I
f
 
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
 
n
u
m
b
e
r
 
h
a
s
 
b
e
e
n
 
c
h
o
s
e
n
 
f
o
r
 
a
 
B
O
M
 
l
i
n
e
 
i
t
e
m
 
i
n
 
t
h
e
 
r
e
l
a
t
e
d
 
B
O
M
 
w
h
i
l
e
 
k
e
e
p
i
n
g
 
t
h
e
 
l
i
n
k
e
d
 
W
o
r
k
s
p
a
c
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
,
 
s
e
l
e
c
t
 
t
o
 
o
p
e
n
 
t
h
e
 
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
 
S
e
a
r
c
h
*
 
p
a
n
e
l
,
 
w
h
e
r
e
 
a
 
s
e
a
r
c
h
 
b
y
 
t
h
e
 
s
u
g
g
e
s
t
e
d
 
p
a
r
t
'
s
 
M
P
N
 
i
s
 
p
e
r
f
o
r
m
e
d
 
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
3
1
7
2
/
A
c
t
i
v
e
B
O
M
_
P
n
l
_
P
r
o
p
e
r
t
i
e
s
_
R
e
l
a
t
e
d
B
O
M
s
_
E
x
p
l
o
r
e
C
o
m
p
o
n
e
n
t
_
D
i
f
f
e
r
e
n
t
M
P
N
_
A
D
2
5
_
3
.
w
e
b
p
?
s
2
9
6
9
6
d
1
7
3
7
5
3
7
3
4
6
4
1
3
)
 
)
.
 
 
I
f
 
a
n
 
a
l
t
e
r
n
a
t
i
v
e
 
p
a
r
t
 
t
h
a
t
 
i
s
 
n
o
t
 
l
i
n
k
e
d
 
t
o
 
a
 
W
o
r
k
s
p
a
c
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
s
 
s
u
g
g
e
s
t
e
d
 
t
o
 
b
e
 
a
d
d
e
d
,
 
s
e
l
e
c
t
 
t
o
 
o
p
e
n
 
t
h
e
 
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
 
S
e
a
r
c
h
*
 
p
a
n
e
l
,
 
w
h
e
r
e
 
a
 
s
e
a
r
c
h
 
b
y
 
t
h
e
 
s
u
g
g
e
s
t
e
d
 
p
a
r
t
'
s
 
M
P
N
 
i
s
 
p
e
r
f
o
r
m
e
d
 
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
3
1
7
2
/
A
c
t
i
v
e
B
O
M
_
P
n
l
_
P
r
o
p
e
r
t
i
e
s
_
R
e
l
a
t
e
d
B
O
M
s
_
E
x
p
l
o
r
e
C
o
m
p
o
n
e
n
t
_
A
l
t
e
r
n
a
t
e
N
o
t
L
i
n
k
e
d
_
A
D
2
5
_
3
.
w
e
b
p
?
s
3
1
0
4
0
d
1
7
3
7
5
3
7
7
0
7
1
9
9
)
 
)
.
 
 
I
f
 
a
n
 
a
l
t
e
r
n
a
t
i
v
e
 
p
a
r
t
 
t
h
a
t
 
i
s
 
l
i
n
k
e
d
 
t
o
 
a
 
W
o
r
k
s
p
a
c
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
s
 
s
u
g
g
e
s
t
e
d
 
t
o
 
b
e
 
a
d
d
e
d
,
 
s
e
l
e
c
t
 
t
o
 
o
p
e
n
 
t
h
e
 
*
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
*
 
p
a
n
e
l
,
 
w
h
e
r
e
 
a
 
s
e
a
r
c
h
 
b
y
 
t
h
a
t
 
l
i
n
k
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
'
s
 
R
e
v
i
s
i
o
n
 
I
D
 
i
s
 
p
e
r
f
o
r
m
e
d
 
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
3
1
7
2
/
A
c
t
i
v
e
B
O
M
_
P
n
l
_
P
r
o
p
e
r
t
i
e
s
_
R
e
l
a
t
e
d
B
O
M
s
_
E
x
p
l
o
r
e
C
o
m
p
o
n
e
n
t
_
A
l
t
e
r
n
a
t
e
_
L
i
n
k
e
d
W
S
C
o
m
p
o
n
e
n
t
_
A
D
2
5
_
1
.
w
e
b
p
?
s
2
4
0
1
0
d
1
7
3
2
5
5
1
5
1
2
0
7
5
)
 
)
.
**Explore Suggested Component** – if a different manufacturer part number has been chosen for a BOM line item in the related BOM and it is linked to another Workspace component, select to open the *Components* panel, where a search by the Revision ID of the Workspace component is performed ( ![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatedBOMs_ExploreSuggestedComponent_DifferentMPN_AD25_5.webp?s31364d1742910348819) ). If the suggested component is not the latest revision, that specific revision will be opened in the *Components* panel ( ![](../../../reference-pics/BOMCoDesign_ExploreSuggestedComponent_NotLatest_AD26_4.webp?s43558d1771512362089) ).
**Open in BOM Portal** – select to open the related BOM in the BOM Portal, on a new tab of you default browser, with the corresponding BOM line item selected.
Click the **See Full Comparison in Altium 365** control to access a richer, detailed comparison on Altium 365 through your browser. Learn more about [BOM Compare](/documentation/altium-365/design-data-comparison#BC) .
The **Price Changes** region shows the **Price per Board** and **Order Price** values according to the selected related BOM and differences in price between the design’s live WIP BOM and the selected related BOM.
## Applying Changes
Where applicable, a difference can be resolved by applying a change from the Managed BOM to the current ActiveBOM document data.
When a change affects only a component's supply chain data, click the ![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatesBOMs_Btn_Apply_AD24_9.webp) button to apply the change directly to the ActiveBOM document.
 
 
I
f
 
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
 
s
u
p
p
l
i
e
r
 
p
u
r
c
h
a
s
i
n
g
 
s
o
l
u
t
i
o
n
 
h
a
s
 
b
e
e
n
 
c
h
o
s
e
n
 
f
o
r
 
a
 
B
O
M
 
l
i
n
e
 
i
t
e
m
 
i
n
 
t
h
e
 
r
e
l
a
t
e
d
 
B
O
M
 
(
a
n
d
 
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
 
n
u
m
b
e
r
 
h
a
s
 
n
o
t
 
b
e
e
n
 
c
h
a
n
g
e
d
)
,
 
p
r
i
o
r
i
t
y
 
1
 
w
i
l
l
 
b
e
 
s
e
t
 
f
o
r
 
t
h
e
 
s
u
g
g
e
s
t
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
3
1
7
2
/
A
c
t
i
v
e
B
O
M
_
P
n
l
_
P
r
o
p
e
r
t
i
e
s
_
R
e
l
a
t
e
d
B
O
M
s
_
A
p
p
l
y
_
A
D
2
5
_
1
.
w
e
b
p
?
s
4
8
5
1
2
d
1
7
3
2
2
8
7
1
6
2
7
8
9
)
 
)
.
 
 
I
f
 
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
 
n
u
m
b
e
r
 
h
a
s
 
b
e
e
n
 
c
h
o
s
e
n
 
f
o
r
 
a
 
B
O
M
 
l
i
n
e
 
i
t
e
m
 
i
n
 
t
h
e
 
r
e
l
a
t
e
d
 
B
O
M
,
 
t
h
i
s
 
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
 
n
u
m
b
e
r
 
w
i
l
l
 
b
e
 
s
e
t
 
a
s
 
t
h
e
 
p
r
i
m
a
r
y
 
s
o
l
u
t
i
o
n
 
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
3
1
7
2
/
A
c
t
i
v
e
B
O
M
_
P
n
l
_
P
r
o
p
e
r
t
i
e
s
_
R
e
l
a
t
e
d
B
O
M
s
_
A
p
p
l
y
_
D
i
f
f
e
r
e
n
t
M
P
N
_
A
D
2
5
_
1
.
w
e
b
p
?
s
3
9
4
8
0
d
1
7
3
2
5
2
3
0
5
4
1
4
9
)
 
)
.
When an alternate part is added to or removed from a BOM line item, click the ![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatesBOMs_Btn_Apply_AD24_9.webp) button to add/remove the suggested [alternative part](/documentation/altium-designer/activebom/managing-solutions#including_an_alternative_part) ( ![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatedBOMs_Apply_AddAlternate_AD25_1.webp?s36210d1732550525574) ).
When a change also affects the component revision (e.g., a different manufacturer part has been chosen for a BOM line item in the related BOM, and the linked Workspace component has changed), click the ![](../../../reference-pics/ActiveBOM_Pnl_Properties_RelatesBOMs_Btn_Apply_Options_AD25_1.webp?s450d1732285419754) button to select an appropriate action:
 
 
*
*
R
e
p
l
a
c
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
*
*
 
–
 
s
e
l
e
c
t
 
t
o
 
o
p
e
n
 
t
h
e
 
*
E
n
g
i
n
e
e
r
i
n
g
 
C
h
a
n
g
e
 
O
r
d
e
r
*
 
d
i
a
l
o
g
 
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
3
1
7
2
/
A
c
t
i
v
e
B
O
M
_
P
n
l
_
P
r
o
p
e
r
t
i
e
s
_
R
e
l
a
t
e
d
B
O
M
s
_
A
p
p
l
y
_
R
e
p
l
a
c
e
C
o
m
p
o
n
e
n
t
_
A
D
2
5
_
5
.
w
e
b
p
?
s
2
1
2
0
0
d
1
7
4
2
9
1
0
4
4
6
5
0
7
)
 
)
.
 
C
o
m
p
l
e
t
e
 
t
h
e
 
E
C
O
 
p
r
o
c
e
s
s
 
t
o
 
r
e
p
l
a
c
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
'
s
 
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
.
 
 
*
*
S
e
t
 
a
s
 
A
l
t
e
r
n
a
t
e
*
*
 
–
 
s
e
l
e
c
t
 
t
o
 
a
d
d
 
t
h
e
 
s
u
g
g
e
s
t
e
d
 
p
a
r
t
 
a
s
 
a
n
 
[
a
l
t
e
r
n
a
t
i
v
e
 
p
a
r
t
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
a
c
t
i
v
e
b
o
m
/
m
a
n
a
g
i
n
g
-
s
o
l
u
t
i
o
n
s
#
i
n
c
l
u
d
i
n
g
_
a
n
_
a
l
t
e
r
n
a
t
i
v
e
_
p
a
r
t
)
 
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
3
1
7
2
/
A
c
t
i
v
e
B
O
M
_
P
n
l
_
P
r
o
p
e
r
t
i
e
s
_
R
e
l
a
t
e
d
B
O
M
s
_
A
p
p
l
y
_
S
e
t
A
s
A
l
t
e
r
n
a
t
e
_
A
D
2
5
_
5
.
w
e
b
p
?
s
4
1
8
9
0
d
1
7
4
2
9
1
0
4
9
1
9
2
4
)
 
)
.
 
T
h
i
s
 
m
a
y
 
b
e
 
a
 
p
r
e
f
e
r
a
b
l
e
 
o
p
t
i
o
n
 
i
f
 
y
o
u
 
w
o
u
l
d
 
l
i
k
e
 
t
o
 
k
e
e
p
 
t
h
e
 
d
e
s
i
g
n
 
i
n
t
a
c
t
.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.