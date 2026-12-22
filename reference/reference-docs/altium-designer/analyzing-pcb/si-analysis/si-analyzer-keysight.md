# SI Analyzer by Keysight

_Source: https://www.altium.com/documentation/altium-designer/analyzing-pcb/si-analysis/si-analyzer-keysight_

More and more modern electronic devices incorporate high-speed PCB designs, and signal speeds grow as the technologies evolve (17 GHz in DDR6, 400 Gbps in QSFP++, etc.). Ensuring signal integrity (SI) is a crucial step in the high-speed design. Failure to meet the requirements of the interface developer is very likely to cause problems in further design stages, manufacturing, and performance.
To perform a Signal Integrity analysis right in the Altium Designer environment, the **SI Analyzer by Keysight** solution is available. Provided as a software extension, the SI Analyzer by Keysight integrates directly with Altium Designer to allow the performing of a range of SI post-layout checks to cover the most important high-speed design parameters:
Impedance
Delay
Insertion Losses (IL)
Return Losses (RL)
If you'd like to learn by watching, check out the [Signal Analyzer by Keysight Tutorials video playlist](https://youtube.com/playlist?list=PL3aaAq2OJU5GF1Q_UV7edBDPsLB7Ytdov&si=gPqflXF4g4WcA8jm) in the Altium Academy.
## Accessing the SI Analyzer by Keysight Functionality
To access the SI Analyzer by Keysight functionality in Altium Designer, the **SI Analyzer by Keysight** software extension must be installed. This extension can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
When you click to download and install the extension, the *End-User License Agreement* opens ( ![](../../../../reference-pics/SIAbK_Dlg_EULA.webp?VersionId=wPyXIWlLquDeMxXZOgXe1UDeHwcY9EI.) ). Clicking **Accept** indicates your acceptance of the EULA terms and conditions; when you do, the installation will continue. Clicking **Close** indicates that you do not accept the EULA terms and conditions, and the installation process will cease.
When the **SI Analyzer by Keysight** software extension is installed, it gives the ability to:
Create a new or open an existing SI Analyzer by Keysight document.
Add and configure nets for an SI analysis.
Review of existing SI analysis results.
Generate an SI analysis report.
However, in order to perform a new SI analysis, you need to be validly subscribed to the SI Analyzer by Keysight. Otherwise, an attempt to start an SI analysis will open the *Analyze Your Nets* dialog, where you can request a free trial ( ![](../../../../reference-pics/SIAbK_Dlg_AnalyzeYourNets_AD26.webp?s5296d1759136365221) ).
## Launching the SI Analyzer by Keysight
To start signal integrity analysis, open the project's PCB document and select **Tools » SI Analyzer by Keysight** from the main menus.
![](../../../../reference-pics/SI_AccessPCB_AD24_6.webp?VersionId=_01fugl0CZw9krm5xQ_DFzUCJ099Udd2)
The SI Analyzer by Keysight document ( `<ProjectName> [SIK]` ) will open and be added to the **Source Documents** area for the project (in the *Projects* panel). The document is initially unsaved. Use the **File » Save As** command from the main menus to save the document at the desired location.
[![](../../../../reference-pics/SIAbK_Document_Pnl_Projects_AD24_6.webp?VersionId=ww3mro12sXynNUCi8QGsJHmCL1g5NxuH)](../../../../reference-pics/SIAbK_Document_Pnl_Projects_AD24_6.webp?VersionId=ww3mro12sXynNUCi8QGsJHmCL1g5NxuH)
After saving an SI Analyzer by Keysight document, running the **Tools » SI Analyzer by Keysight** command from the main menus of the PCB editor will create another SI Analyzer by Keysight document that can be used to configure another signal integrity analysis. To work on a previously created SI Analyzer by Keysight document, open it by double-clicking its entry in the *Projects* panel.
If the PCB design is changed after creating the SI Analyzer by Keysight document, the document becomes outdated, and the **PCB data is outdated** warning message is shown at the top-right of the document. In this case, nets cannot be managed for the document, and an analysis cannot be run. To update the SI Analyzer by Keysight document with the PCB data, click the **Refresh** control next to the warning message.
## Preparing for Analysis
### Adding Nets to be Analyzed
After launching the SI Analyzer by Keysight, the PCB data are imported (in the ODB++ format) to the solver. At this stage, you can define the list of nets to be analyzed and assign specifications to them. To do this, click the **Manage Nets** button at the top of the SI Analyzer by Keysight document or use the **Edit » Manage Nets** command from the main menus (alternatively, if there are no nets in the document, the **Manage Nets** button is also available in the center of the document). The *Manage Nets* dialog opens, presenting the list of the PCB's net, differential pair and xSignal classes.
Differential pair and xSignal classes of the PCB design are initially added to the document automatically when it is created.
If a class does not contain objects, it will not be available for selection in the
Manage Nets
dialog.
![](../../../../reference-pics/SIAbK_Dlg_ManageNets_Access_AD24_6.webp?VersionId=ou.sK573iO8Vo6T9UkDXa2rwfytP03X4)
Enable the check box for each required class (or use the checkbox in the grid header to select all classes). Optionally, click the cell in the **Specifications** column to display a pop-up and select the required specification(s) that will define constraints for the selected class (which can be redefined later if required – learn more ). You can select from built-in or user-defined specifications (the **Specifications** tab of the pop-up) or, for a class, define the required constraint values manually (the **Custom Constraints** tab of the pop-up).
[![](../../../../reference-pics/SIAbK_Dlg_ManageNets_AssignSpecification.webp?VersionId=xswXuz5QNpd5mWOJZhFWxtPN4_roIZrM)](../../../../reference-pics/SIAbK_Dlg_ManageNets_AssignSpecification.webp?VersionId=xswXuz5QNpd5mWOJZhFWxtPN4_roIZrM)
It is not possible to apply specifications that define constraints of the same type. For example, it is not possible to apply two specifications if they both define **Impedance** constraints ( ![](../../../../reference-pics/SIAbK_Dlg_ManageNets_AssignSpecification_Conflict.webp?VersionId=p67SUWpssfMYqUAHM9lDq06pO6hvKA5R) ).
Refer to the Managing Specifications section to learn more about managing built-in or user-defined specifications.
You can also expand the **All Nets** list at the bottom of the dialog to select and assign specification(s) to individual nets in the design.
![](../../../../reference-pics/SIAbK_Dlg_ManageNets_AllNets.webp?VersionId=G9XD9XPNP19UhNgMLhTlmpQ.GRGU.BkT)
After clicking **OK** in the dialog, selected classes will be shown in the SI Analyzer by Keysight document. If a net was selected in the **All Nets** region of the *Manage Nets* dialog, it will be shown in the **All Nets** class entry. Expand a class entry to see its nets/xSignals.
![](../../../../reference-pics/SIAbK_NetClassesExpanded_AD24_6.webp?VersionId=TUnTLhDC4a2C1N0WIA82pb3TrGt_3jDe)
The control at the right of a net in the **All Nets** region or a class reflects the name(s) of specification(s) assigned to this class/net (or, if custom constraints have been assigned, the control will be named **Constraints Set** and reflect the defined constraint types). If no specification has been assigned, the control will be named **Assign Specification** . Click the control to change the specification assignment as required, similarly to how it is done via the *Manage Nets* dialog as described above . ![](../../../../reference-pics/SIAbK_Document_AssignSpecification_AD24_6.webp?VersionId=N184TAnF_.r4_okyKJiMUxFDK9uBtlyk)
An individual net/xSignal is labeled in the document with the ![](../../../../reference-pics/SIAbK_Icn_Net.webp?VersionId=9MMb2ItcW5D4JnO8izEe5tp5GafCdS4b) icon. If a net is part of a differential pair, it will be added to the SI Analyzer by Keysight document as a differential pair, with this net's counterpart, and its entry will have the ![](../../../../reference-pics/SIAbK_Icn_DiffPair.webp?VersionId=fDWNDkPozaJdgnXt_12jGdbneFEuEPmt) icon.
Expand an entry for a net/xSignal or differential pair to see its constituent objects (pads, tracks, arcs and vias) in the **Transmission Line** region. Hover the cursor over an object's tile and click the ![](../../../../reference-pics/SI_NetObject_CrossProbe_AD24_0.webp?VersionId=FsWHS_tCZouh7wzfxIYt8im.u3RW0mqb) icon to cross-probe to this object in the PCB.
![](../../../../reference-pics/SIAbK_Net_TransmissionLine.webp?VersionId=YlvH8pxEl984T6GI9U4TD2NOoFXGVEpa)
To remove a class or an individually added net from the document, click the ![](../../../../reference-pics/SIAbK_Btn_Remove.webp?VersionId=nHoK47u4xgsFhvP2S8..W_K8LMOvgR5X) button at the right of its entry.
### Managing Specifications
The *Manage Specifications* dialog, accessed by clicking the **Manage Specifications** button at the top of the SI Analyzer by Keysight document, allows you to manage both built-in and user-defined specifications. Specifications can then be assigned to a class or net to quickly define constraints for it as described in the previous section.
![](../../../../reference-pics/SIAbK_Dlg_ManageSpecifications_AD24_6.webp?VersionId=0ipQ8dxRfVJkiidjm_i3deg12KQB7LQN)
The left-hand side of the dialog presents the list of currently defined specifications. Each specification is listed in terms of its name and one or more types of constraints it defines. Use the **Search** field at the top of the specification list to find the required specifications. As you type your search string, the list will be filtered to present only the specifications with relevant names.
Select a specification in the list to display its details (name, whether it is a Built-In or User-Defined specification, and constraints) on the right-hand side of the dialog.
To create a new specification, click the Add New button at the bottom-left of the specification list. The right-hand side of the dialog will be presented with controls to define the specification:
 
 
D
e
f
i
n
e
 
t
h
e
 
n
a
m
e
 
o
f
 
t
h
e
 
n
e
w
 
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
 
u
s
i
n
g
 
t
h
e
 
*
*
S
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
 
N
a
m
e
*
*
 
f
i
e
l
d
.
 
 
S
e
l
e
c
t
 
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
 
t
y
p
e
(
s
)
 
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
h
i
s
 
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
 
t
o
 
d
e
f
i
n
e
 
u
s
i
n
g
 
c
h
e
c
k
b
o
x
e
s
:
 
*
*
I
m
p
e
d
a
n
c
e
*
*
 
,
 
*
*
D
e
l
a
y
*
*
 
,
 
*
*
I
n
s
e
r
t
i
o
n
 
L
o
s
s
e
s
 
(
I
L
)
*
*
 
,
 
a
n
d
/
o
r
 
*
*
R
e
t
u
r
n
 
L
o
s
s
e
s
 
(
R
L
)
*
*
 
.
 
 
F
o
r
 
e
n
a
b
l
e
d
 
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
 
t
y
p
e
s
,
 
d
e
f
i
n
e
 
t
h
e
i
r
 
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
 
v
a
l
u
e
s
.
 
F
o
r
 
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
s
 
o
f
 
t
h
e
 
*
*
I
m
p
e
d
a
n
c
e
*
*
 
a
n
d
 
*
*
D
e
l
a
y
*
*
 
t
y
p
e
s
,
 
u
s
e
 
t
h
e
 
t
e
x
t
 
f
i
e
l
d
s
 
p
r
o
v
i
d
e
d
.
 
F
o
r
 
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
s
 
o
f
 
t
h
e
 
*
*
I
n
s
e
r
t
i
o
n
 
L
o
s
s
e
s
 
(
I
L
)
*
*
 
a
n
d
 
*
*
R
e
t
u
r
n
 
L
o
s
s
e
s
 
(
R
L
)
*
*
 
t
y
p
e
s
,
 
y
o
u
 
c
a
n
 
a
d
d
,
 
e
d
i
t
,
 
a
n
d
 
r
e
m
o
v
e
 
b
o
u
n
d
s
 
t
o
 
f
o
r
m
 
a
n
 
a
r
e
a
 
o
f
 
r
e
s
t
r
i
c
t
e
d
 
a
n
d
 
a
l
l
o
w
e
d
 
l
o
s
s
 
v
a
l
u
e
s
 
i
n
 
t
h
e
 
r
e
q
u
i
r
e
d
 
f
r
e
q
u
e
n
c
y
 
r
a
n
g
e
.
 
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
3
9
2
/
S
I
A
b
K
_
D
l
g
_
M
a
n
a
g
e
S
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
_
N
e
w
_
A
D
2
4
_
6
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
O
M
j
b
j
P
x
W
s
y
0
H
J
j
6
c
S
V
9
u
u
L
R
w
s
6
A
e
i
G
R
3
)
 
 
O
n
c
e
 
t
h
e
 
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
 
i
s
 
d
e
f
i
n
e
d
 
a
s
 
r
e
q
u
i
r
e
d
,
 
c
l
i
c
k
 
t
h
e
 
*
*
S
a
v
e
*
*
 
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
 
o
f
 
t
h
e
 
r
i
g
h
t
-
h
a
n
d
 
s
i
d
e
 
o
f
 
t
h
e
 
d
i
a
l
o
g
 
t
o
 
c
r
e
a
t
e
 
i
t
,
 
o
r
 
c
l
i
c
k
 
*
*
C
a
n
c
e
l
*
*
 
t
o
 
q
u
i
t
 
w
i
t
h
o
u
t
 
c
r
e
a
t
i
n
g
.
 
N
o
t
e
 
t
h
a
t
 
i
t
 
i
s
 
n
o
t
 
p
o
s
s
i
b
l
e
 
t
o
 
c
r
e
a
t
e
 
a
 
n
e
w
 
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
 
w
i
t
h
 
a
 
n
a
m
e
 
a
l
r
e
a
d
y
 
u
s
e
d
 
o
r
 
w
i
t
h
 
i
n
v
a
l
i
d
 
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
 
v
a
l
u
e
s
 
i
n
 
e
n
a
b
l
e
d
 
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
s
.
A new specification can also be created by duplicating an existing one (either user-defined or built-in). Select a specification to be duplicated in the list and then click the Duplicate button at the bottom-left of the specification list. A new specification initially named *<OriginalSpecificationName>* (Copy) and with the same constraints as the original one will be created and ready for editing on the right-hand side of the dialog. Make changes as required and click the Save button at the top to create the specification or click Cancel to quit without creating.
To edit a user-defined specification, click the button on the right-hand side of the dialog when the specification is selected in the list. Make changes as required and click the Save button at the top to save the changes or click Cancel to quit without applying any changes.
To remove a specification (either user-defined or built-in), click the button on the right-hand side of the dialog when the specification is selected in the list.
Removed built-in specifications can be restored by right-clicking in the specification list and selecting the Restore Built-In Spec command. Used-defined specifications will not be affected by this command.
### Defining Constraints
Each net will be analyzed to determine if it is sufficient against the specified constraints. If a specification has been selected for the parent class, constraints are defined by this specification.
To explore the current constraints of a net/xSignal or differential pair, select the **Constraints** tab when its entry is expanded.
[![](../../../../reference-pics/SIAbK_Document_Net_ConstraintsTab.webp?VersionId=m497X9DHFdQRWnkXaipa33JEBTdYdowf)](../../../../reference-pics/SIAbK_Document_Net_ConstraintsTab.webp?VersionId=m497X9DHFdQRWnkXaipa33JEBTdYdowf)
Click a constraint value to edit this constraint in the pop-up that appears.
[![](../../../../reference-pics/SIAbK_Document_EditConstraint.webp?VersionId=yte8vITXOKoe85KIklycmLZi0GS4vJx6)](../../../../reference-pics/SIAbK_Document_EditConstraint.webp?VersionId=yte8vITXOKoe85KIklycmLZi0GS4vJx6)
Note that if a constraint value has been changed manually, the **Custom constraints are used** warning message will be shown in the corresponding entry.
[![](../../../../reference-pics/SIAbK_Document_CustomConstraintsAreUsed.webp?VersionId=p8NMsTlht9OPLE.dv22LE8NO.iwi3qRm)](../../../../reference-pics/SIAbK_Document_CustomConstraintsAreUsed.webp?VersionId=p8NMsTlht9OPLE.dv22LE8NO.iwi3qRm)
## Running an Analysis
With the configuration complete, you can run an analysis for all added nets, a specific class, or a specific net. Click the **Analyze All** button at the top-right of the SI Analyzer by Keysight document to analyze all nets or the **Analyze** button for an entry of a specific class or net to analyze only this class/net.
[![](../../../../reference-pics/SIAbK_Doc_Analyze_AD24_6.webp?VersionId=wIB3DJ5l2Pxkvq9QEOvdnRloET7HQNwA)](../../../../reference-pics/SIAbK_Doc_Analyze_AD24_6.webp?VersionId=wIB3DJ5l2Pxkvq9QEOvdnRloET7HQNwA)
## Exploring the Results
Once the analysis is finished, its results are presented in the SI Analyzer by Keysight document. The **Analyzed** message will be shown at the top-right of the document. If all analyzed nets suffice the constraints, the **All Passed** text will be shown next to the message. Otherwise, the **Failed** text will be shown, with the number of the nets that do not meet the constraints.
[![](../../../../reference-pics/SIAbK_Analyzed_Doc_AD24_6.webp?VersionId=lTjaFX1w39Gp8cxOvM.jAAxND8qFnFQH)](../../../../reference-pics/SIAbK_Analyzed_Doc_AD24_6.webp?VersionId=lTjaFX1w39Gp8cxOvM.jAAxND8qFnFQH)
If all nets in a class pass the analysis, the **Success** text will be shown for its entry. Otherwise, the **Failed** text will be shown.
[![](../../../../reference-pics/SIAbK_Analyzed_Classes_AD24_6.webp?VersionId=ir80Mm8Mcj0YknRQE24EGPAOaWjXxGko)](../../../../reference-pics/SIAbK_Analyzed_Classes_AD24_6.webp?VersionId=ir80Mm8Mcj0YknRQE24EGPAOaWjXxGko)
Expand a class entry to see the calculated values (impedance, delay, insertion losses, and return losses) for each analyzed net in that class. Values that meet the constraints are shown in green; values that do not meet the constraints are shown in red.
[![](../../../../reference-pics/SIAbK_Analyzed_Nets_AD24_6.webp?VersionId=0OiffAlwrI8yaQwauxjO11FBng2WGP6R)](../../../../reference-pics/SIAbK_Analyzed_Nets_AD24_6.webp?VersionId=0OiffAlwrI8yaQwauxjO11FBng2WGP6R)
Expand a net entry to see the calculated values for this net on the **Results** tab. Also, tiles of net objects that do not meet the constraints have a red border in the **Transmission Line** region, and the failed value is shown in red.
[![](../../../../reference-pics/SIAbK_Analyzed_Net_Results.webp?VersionId=tJ9o5ZhLVpsbPvkqlE8pRcAST6k3MijX)](../../../../reference-pics/SIAbK_Analyzed_Net_Results.webp?VersionId=tJ9o5ZhLVpsbPvkqlE8pRcAST6k3MijX)
If the PCB design is changed after analysis, the analysis data becomes outdated. After refreshing the SI Analyzer by Keysight document itself with the new PCB data (by clicking Refresh next to the PCB data is outdated warning message at the top-right of the document), the Analysis data is outdated, please re-analyze warning message will be shown. Click the Analyze All button to refresh the analysis data with the updated design data.
Note that assigned specification or constraint values can be changed after running an analysis. When doing so, the calculated values will be compared against the new constraints, and their success/failed state will be updated correspondingly.
To see the analysis results for a class or net/xSignal/differential pair within the PCB, click the associated **Show on PCB** button.
[![](../../../../reference-pics/SIAbK_ShowOnPCB_Class_Net_AD24_6.webp?VersionId=ztYahIYsz8TUCCknvIDOsV3K.vwkYEI9)](../../../../reference-pics/SIAbK_ShowOnPCB_Class_Net_AD24_6.webp?VersionId=ztYahIYsz8TUCCknvIDOsV3K.vwkYEI9)
### The SI Analyzer by Keysight Panel
In the PCB editor, the analysis process and results are controlled through the *SI Analyzer by Keysight* panel. Note that the panel is added to the list of available panels (via the **Panels** button) after a signal integrity analysis has been performed and the **Show on PCB** button has been clicked.
#### Simulated Signal
![](../../../../reference-pics/Pnl_SIAbK_Top.webp?VersionId=AaIuoEXIV_rQ2kor0y0X4cvQfOdENfb2)
Simulated Signal – use to select the class or net/xSignal/differential pair you want to be displayed as a heatmap in the design space.
Only nets with violations – when this option is on, only entities that currently have a violation are available in the drop-down. Clear this option to list all analyzed entities.
Show Heatmap – when this option is on, a heatmap is displayed in the design space for the entity currently selected in the Simulated Signal drop-down.
Below these controls, the panel has two tabs, **General** and **Heatmap** . The options in these tabs apply to the entity currently selected in the **Simulated Signal** drop-down.
#### Heatmap
The **Heatmap** tab on the *SI Analyzer by Keysight* panel is used to control what data is presented as a heatmap, either the impedance or delay, and how color is applied to the impedance/delay. Note that these heatmap setting controls are only available when the **Show Heatmap** option is enabled.
Use the **Impedance** and **Delay** buttons to switch between two modes. The entire net is colored to reflect the impedance/delay at every location along the net as follows:
For impedance, the closer the impedance to the Z0 target, the greener the color, and the further the impedance from the Z0 target, the redder the color. Calculated values below the minimum and above the maximum are displayed in red.
For delay, the larger the delay, the hotter (redder) the color, and the smaller the delay, the colder the color. Calculated values below the minimum are displayed in blue, and values above the maximum are displayed in red.
The colored scale reflects how the color is applied. The min and max values can be adjusted by clicking and dragging on the slider, or by entering a new value in the fields below. The scale is also displayed as a colored bar in the design space, below the PCB.
Enable the **Color focus on results** option to highlight the entity currently selected in the **Simulated Signal** drop-down and filter out other objects in the PCB.
[![An example of a heatmap shown for impedance calculations.](../../../../reference-pics/Pnl_SIAbK_Heatmap_Impedance.webp?VersionId=jrWRJN4x3vhhHvGJAFbTy3_gGpl2yH.b)](../../../../reference-pics/Pnl_SIAbK_Heatmap_Impedance.webp?VersionId=jrWRJN4x3vhhHvGJAFbTy3_gGpl2yH.b)
An example of a heatmap shown for impedance calculations.
[![An example of a heatmap shown for delay calculations.](../../../../reference-pics/Pnl_SIAbK_Heatmap_Delay.webp?VersionId=yNSSb7Vwrytpd.2HPtV7NZ_LP.s2yfmZ)](../../../../reference-pics/Pnl_SIAbK_Heatmap_Delay.webp?VersionId=yNSSb7Vwrytpd.2HPtV7NZ_LP.s2yfmZ)
An example of a heatmap shown for delay calculations.
#### Violation Detection
If the analysis detects a constraint violation for the entity currently selected in the **Simulated Signal** drop-down, they are listed in the **Violations** region of the **General** tab of the *SI Analyzer by Keysight* panel.
Use the buttons at the top of the region to define which violation types should be displayed in the list.
Use the Analyze button at the bottom of the region to rerun the SI analysis. This can be used to quickly check if the entity suffices the constraint after changes are applied in the PCB editor, without returning to the SI Analyzer by Keysight document.
![](../../../../reference-pics/Pnl_SIAbK_Heatmap_Violations.webp?VersionId=aRMlkyt6OUWyljOVe0T2_jg4IPu2zZmk)
#### Probes
The **Probes** region of the *SI Analyzer by Keysight* panel is used to place measurement probes directly on the PCB. Probes can either measure impedance or delay, the type of measurement is determined by the current heatmap mode of the board.
Probes can either be a single probe, to measure an absolute value at the probe site, or a difference probe, to measure the difference between the two probe sites. Both types of probes are placed by clicking the **Add** button in the **Probes** region of the panel. To place a single probe, click at the required location then right-mouse click (or press **Esc** ). To place a difference probe, click once to define the first probe site, then click a second time to define the second probe site. Once a probe has been defined, the measurement results will be displayed in the panel.
[![An example of a single probe](../../../../reference-pics/Pnl_SIAbK_Probe_Single.webp?VersionId=FGRlGzmAPzD.aQtsXV1OiILtmOgwjMi9)](../../../../reference-pics/Pnl_SIAbK_Probe_Single.webp?VersionId=FGRlGzmAPzD.aQtsXV1OiILtmOgwjMi9)
An example of a single probe
[![An example of a difference probe](../../../../reference-pics/Pnl_SIAbK_Probe_Diff.webp?VersionId=MF1ikhxvcMMC7lATb_7fZGiejA.Si78G)](../../../../reference-pics/Pnl_SIAbK_Probe_Diff.webp?VersionId=MF1ikhxvcMMC7lATb_7fZGiejA.Si78G)
An example of a difference probe
Click a probe entry in the panel to show its location(s) on the PCB. Select a probe entry in the panel and click the ![](../../../../reference-pics/Pnl_SIAbK_Btn_RemoveProbe.webp?VersionId=TKFYCn.9g71LQJWds_L376fqzikMf.xt) button at the bottom of the region to remove the probe.
Click the **Add to Report** button to create an image of the PCB at the selected probe location. The image will display in the **Image Captures** region of the panel, identified by a **Probe** badge. Hover the cursor over the screenshot to display the probe details.
![](../../../../reference-pics/Pnl_SIAbK_Probe_ImageCaption.webp?VersionId=o06PzMRJB9gCdiTvvsatfkSBndxGeIzZ)
#### Image Captures
The image capture functionality in the *SI Analyzer by Keysight* panel can be used to capture a design-specific screenshot, which can then be included in a report.
To take a picture of a specific area of the board, first, arrange the view of the board in the design space so that the elements you want to be included in the capture are visible. Once ready, click the **Add** button in the **Image Captures** region of the panel to capture the screenshot. You can continue to change your view of the board and add more images.
[![](../../../../reference-pics/Pnl_SIAbK_ImageCaptures.webp?VersionId=nqrsw8H7HHPoqZyVzMRrXPRNDyvm.2Ja)](../../../../reference-pics/Pnl_SIAbK_ImageCaptures.webp?VersionId=nqrsw8H7HHPoqZyVzMRrXPRNDyvm.2Ja)
To delete an image, hover the cursor over the image to reveal the ![](../../../../reference-pics/Pnl_SIAbK_Btn_RemoveImage.webp?VersionId=3HT4vwREQ3f1Tkbj_5z0jQ8IQXTBQhtc) button, then click it to delete.
Image captures are stored with the SI Analyzer by Keysight document. To save images, save the document.
## Reporting the Results
To generate a full analysis report, click the **Full Report** button at the top of the SI Analyzer by Keysight document. The full report includes a section for each class (and the **All Nets** entry for individually added nets outside of net classes).
[![](../../../../reference-pics/SIAbK_FullReport.webp?VersionId=oieC0UdBkzBci06DWrJjYps4.R6LWj8E)](../../../../reference-pics/SIAbK_FullReport.webp?VersionId=oieC0UdBkzBci06DWrJjYps4.R6LWj8E)
Within the full report, click a net class name (or the net name in the **All Nets** list) to see a detailed report for it, including:
Name of the net class or net.
Assigned specification(s).
Constraint check summary. Click a failed check entry to see recommendations for fixing related issues.
Layer Stackup for the board.
Constraint checks for each net. Expand a net entry to see constraint checks for each object of this net.
Insertion losses chart.
Return losses chart.
[![](../../../../reference-pics/SIAbK_Report_Class.webp?VersionId=W1VzM9rwBgbHCcbitIT_nNc_1gvtWHWu)](../../../../reference-pics/SIAbK_Report_Class.webp?VersionId=W1VzM9rwBgbHCcbitIT_nNc_1gvtWHWu)
When exploring a detailed report, click the **Show on PCB** button to open the PCB and the *SI Analyzer by Keysight* panel to explore the class/net.
### Working with Charts
The insertion losses and return losses charts show the corresponding waveforms for each net in the class being explored. The red area on the chart indicates the restricted zone defined by the constraints.
![](../../../../reference-pics/SIAbK_Report_ILChart.webp?VersionId=IioGdI3k_YWC0P4Tu8eaJ7vcyHzoc5g7)
![](../../../../reference-pics/SIAbK_Report_RLChart.webp?VersionId=bFmLlag0rc4ybtKXv8eUIThNyp.1KkGV)
Use the drop-down at the top-right of the insertion losses or return losses chart to manage the nets shown in the chart. All nets, failed nets, or specific net(s) can be shown.
Click a waveform name at the right of the chart to highlight it by dimming other waveforms. Click a waveform name again to clear highlighting.
Scroll the mouse wheel to zoom relative to the mouse pointer position on a chart. When the mouse pointer is on a chart axis, scroll the mouse to zoom relative to the pointer position on this axis only (the scale of the other axis will not change).
Data measurements can be taken by using measurement cursors. Two cursors are available, which can be added to the same or different waveforms on a chart. Right-click a waveform name at the right of the chart and use the **Cursor A** and **Cursor B** commands from the context menu to enable/disable the cursors. Move the cursor by clicking and dragging its tab. Measured data for an enabled cursor is shown at the bottom of the chart. ![An example of cursors A and B added to the same waveform.](../../../../reference-pics/SIAbK_Report_Cursors.webp?VersionId=lTYfEg3m7kZPjPOFADW0arePUkGr_R41)
An example of cursors A and B added to the same waveform.
### Exporting the Report
Click the **Save Report** button to save the report in HTML format. Use the subsequent *Report Settings* dialog to configure which nets (when the dialog is accessed from the full report) and specific data will be included in the report.
[![](../../../../reference-pics/SIAbK_Dlg_ReportSettings_Access.webp?VersionId=1TVFOrSAyD86OODgeA3YGj.Dsfk5N32Q)](../../../../reference-pics/SIAbK_Dlg_ReportSettings_Access.webp?VersionId=1TVFOrSAyD86OODgeA3YGj.Dsfk5N32Q)
After clicking the **Generate Report** button, the report is stored in a sub-folder in the project folder named `\SiAnalyzerByKeysight_Output\HTMLReport\<ProjectName>.sik_<CurrentDate>_<CurrentTime>` . All of the images in the report are stored in an `\Images` sub-folder.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.