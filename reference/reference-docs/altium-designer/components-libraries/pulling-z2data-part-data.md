# Pulling Part Data from Z2Data

_Source: https://www.altium.com/documentation/altium-designer/components-libraries/pulling-z2data-part-data_

The Z2Data integration provides advanced comprehensive supply chain and component data, including detailed part datasheet, lifecycle data, RoHS & REACH status, and Z2Data’s proprietary 6-point part scoring algorithm.
The Z2Data integration is paid functionality that is currently in the early access stage. To become an early adopter of the functionality, contact us using the form on the [Altium 365 Z2Data Integration page](https://www.altium.com/capabilities/supply-chain/z2data) .
Note that after getting access to the functionality, the Z2Data application must be configured on the **Admin – Extensions** page of your Altium 365 Workspace's browser interface – [learn more](/documentation/altium-365/exploring-browser-based-interface#z2_setup) .
If you have access to the Z2Data integration functionality, you can pull high-quality data provided by Z2Data for manufacturer parts as described below.
Data entries related to Z2Data are marked with the ![](../../../reference-pics/Icn_Z2Data.webp?VersionId=dwe4sFmQ7gz84AHew1K3Ob7SW9J0LnhP) icon.
A user must have
Paid Part Info
permission to be able to pull data from Z2Data. To learn more about managing permissions, refer to the
Setting Global Operation Permissions for a Workspace
page.
## Getting Advanced Part Data from Z2Data
The places described below allow getting data from Z2Data.
When the required manufacturer part is selected in the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) , click the **Get Z2Data Advanced Part Data** control in the parameter list region of the panel's **Details** pane. [![](../../../reference-pics/Pnl_MPS_Parameters_GetZ2Data_AD24.webp?VersionId=Bjh047af6mItCx7uQKcaOd7zItfgOYOg)](../../../reference-pics/Pnl_MPS_Parameters_GetZ2Data_AD24.webp?VersionId=Bjh047af6mItCx7uQKcaOd7zItfgOYOg)
When [exploring a part choice for a component](/documentation/altium-designer/components-libraries/adding-supply-chain-information-component#accessing_the_part_choices_list) or a [solution in an ActiveBOM document](/documentation/altium-designer/activebom/managing-solutions) , the entry will include an additional **Parameters** control. The number in parentheses reflects the current number of manufacturer part parameters. Click it to display a pop-up with a list of available manufacturer part parameters, then click the **Get Z2Data Advanced Part Data** control at the bottom of the pop-up. ![](../../../reference-pics/PartChoice_Parameters_GetZ2Data_AD24.webp?VersionId=6Rba4zjD7HZ4WqtQimHaoVZhTMU5gykT) ![](../../../reference-pics/ActiveBOM_Solution_Parameters_GetZ2Data_AD24.webp?VersionId=jOmrhOgtjfVJzKqqfBDhzZo7pkiTO0B7)
When creating a Workspace library component from a manufacturer part search (by saving a manufacturer part from the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) or by [searching for a manufacturer part through the Component editor in its Single Component Editing mode](/documentation/altium-designer/components-libraries/single-component-editing#CTCFAPS) ), click the **Get Z2Data Advanced Part Data** control on the **Parameters** tab of the *Use Component Data* dialog. [![](../../../reference-pics/Dlg_UseComponentData_GetZ2Data_AD24_5.webp?VersionId=LGvULNSEW4ZTb3aeUiPynslFJxoSo5e1)](../../../reference-pics/Dlg_UseComponentData_GetZ2Data_AD24_5.webp?VersionId=LGvULNSEW4ZTb3aeUiPynslFJxoSo5e1)
In an ActiveBOM document, columns of data from Z2Data can be made visible in the document from the [Select columns dialog](/documentation/altium-designer/activebom/creating-document#select_columns_dlg) or the [Columns tab of the Properties panel](/documentation/altium-designer/activebom/creating-document#columns_activebom) . Note that adding a Z2Data parameter column will pull Z2Data data and, hence, use the quota from your Z2Data package for all components listed in the ActiveBOM document. [![](../../../reference-pics/ActiveBOM_SelectColumn_Z2_AD24.webp?VersionId=_BfM4KW6GQgQDiLD1j_YbCkpenSbDLjU)](../../../reference-pics/ActiveBOM_SelectColumn_Z2_AD24.webp?VersionId=_BfM4KW6GQgQDiLD1j_YbCkpenSbDLjU)
Columns of data from Z2Data can also be made available when:
Browsing the BOM data view for a project through Altium 365's Web Viewer interface – learn more .
Browsing the BOM Portal 's documents – learn more .
## What Z2Data Integration Provides
After getting data from Z2Data for a manufacturer part, the following is available for this part.
### Part Parameters
Parameters provided by Z2Data become available in the following locations:
The parameter list in the **Details** pane of the *Manufacturer Part Search* panel. [![](../../../reference-pics/Pnl_MPS_Parameters_Z2_AD24.webp?VersionId=wTF9QVzoB_vFuHvfCHnnww7Ik.N352wu)](../../../reference-pics/Pnl_MPS_Parameters_Z2_AD24.webp?VersionId=wTF9QVzoB_vFuHvfCHnnww7Ik.N352wu) Z2Data parameters are also supported in the **Selected Part Details** pane of the *Manufacturer Part Search* panel when comparing two selected parts – [show image](../../../reference-pics/Pnl_MPS_Parameters_Compare_Z2_AD24.webp) . Note that when searching for parts in the *Manufacturing Part Search* panel, the search will not be performed by data from Z2Data.
The parameter list available by clicking the **Parameters** control in a part choice or ActiveBOM solution. ![](../../../reference-pics/PartChoice_Parameters_Z2_AD24.webp?VersionId=C2nZzsAvNXYoWS0.ePCnK1Ez6.3IWlOw) ![](../../../reference-pics/ActiveBOM_Solution_Parameters_Z2_AD24.webp?VersionId=JbvUL4mp9v.sB56QQZTdMwrtPGMQCyjK)
The **Parameters** tab of the *Use Component Data* dialog is where data can be opted to be included in the new component. [![](../../../reference-pics/Dlg_UseComponentData_Parameters_Z2_AD24_5.webp?VersionId=r9unniuqPlrGjpH1p7JCwhzQ9yTU7iWT)](../../../reference-pics/Dlg_UseComponentData_Parameters_Z2_AD24_5.webp?VersionId=r9unniuqPlrGjpH1p7JCwhzQ9yTU7iWT) Note that the following Z2Data parameters are not included in the **Parameters** list: **Lifecycle** **YTEOL**
The corresponding data column made visible in the ActiveBOM document. [![](../../../reference-pics/ActiveBOM_Column_Z2_AD24.webp?VersionId=GVO0yZgQkcxfRIMiHPQKbJ4QoENavukF)](../../../reference-pics/ActiveBOM_Column_Z2_AD24.webp?VersionId=GVO0yZgQkcxfRIMiHPQKbJ4QoENavukF)
Parameters available from Z2Data, as well as their possible values, are described in the collapsible section below.
**Parameters Available from Z2Data**
Lifecycle – lifecycle status indicates the current production state of a component. Possible values:
 
 
P
r
e
v
i
e
w
 
–
 
t
h
e
 
p
a
r
t
 
h
a
s
 
j
u
s
t
 
b
e
e
n
 
i
n
t
r
o
d
u
c
e
d
 
a
n
d
 
i
s
 
i
n
 
p
r
e
v
i
e
w
.
 
 
A
c
t
i
v
e
 
–
 
t
h
e
 
p
a
r
t
 
i
s
 
i
n
 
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
.
 
 
A
c
t
i
v
e
 
(
N
R
N
D
)
 
–
 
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
 
h
a
s
 
s
t
a
t
e
d
 
t
h
e
 
p
a
r
t
 
i
s
 
N
o
t
 
R
e
c
o
m
m
e
n
d
e
d
 
f
o
r
 
N
e
w
 
D
e
s
i
g
n
s
,
 
i
n
d
i
c
a
t
i
n
g
 
t
h
e
y
 
w
i
l
l
 
p
o
t
e
n
t
i
a
l
l
y
 
o
b
s
o
l
e
t
e
 
t
h
e
 
p
a
r
t
.
 
 
L
a
s
t
 
T
i
m
e
 
B
u
y
 
–
 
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
 
i
s
 
o
b
s
o
l
e
t
i
n
g
 
t
h
e
 
p
a
r
t
 
a
n
d
 
h
a
s
 
i
s
s
u
e
d
 
a
 
L
a
s
t
 
T
i
m
e
 
B
u
y
 
n
o
t
i
c
e
.
 
 
O
b
s
o
l
e
t
e
 
–
 
t
h
e
 
p
a
r
t
 
i
s
 
n
o
 
l
o
n
g
e
r
 
i
n
 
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
.
 
 
R
e
-
A
c
t
i
v
e
 
–
 
t
h
e
 
p
a
r
t
 
h
a
s
 
b
e
e
n
 
o
b
s
o
l
e
t
e
d
 
t
h
e
n
 
b
r
o
u
g
h
t
 
b
a
c
k
 
t
o
 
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
.
 
 
U
n
k
n
o
w
n
 
–
 
t
h
e
 
l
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
 
o
f
 
t
h
e
 
p
a
r
t
 
c
o
u
l
d
 
n
o
t
 
b
e
 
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
.
 
 
A
c
t
i
v
e
 
(
U
n
c
o
n
f
i
r
m
e
d
)
 
–
 
t
h
i
s
 
p
a
r
t
 
i
s
 
p
o
t
e
n
t
i
a
l
l
y
 
i
n
 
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
 
b
u
t
 
Z
2
D
a
t
a
 
c
a
n
 
n
o
t
 
a
c
c
u
r
a
t
e
l
y
 
c
o
n
f
i
r
m
 
t
h
e
 
l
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
.
 
 
O
b
s
o
l
e
t
e
 
(
U
n
c
o
n
f
i
r
m
e
d
)
 
–
 
t
h
i
s
 
p
a
r
t
 
i
s
 
p
o
t
e
n
t
i
a
l
l
y
 
n
o
 
l
o
n
g
e
r
 
i
n
 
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
 
b
u
t
 
Z
2
D
a
t
a
 
c
a
n
 
n
o
t
 
a
c
c
u
r
a
t
e
l
y
 
c
o
n
f
i
r
m
 
t
h
e
 
l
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
.
RoHS Status – RoHS status determines whether the part complies with the Restriction of Hazardous Substances Directive in the EU. Possible values:
 
 
C
o
m
p
l
i
a
n
t
 
–
 
t
h
e
 
p
a
r
t
 
i
s
 
c
o
m
p
l
i
a
n
t
 
w
i
t
h
 
E
U
 
R
o
H
S
 
r
e
s
t
r
i
c
t
i
o
n
s
.
 
 
C
o
m
p
l
i
a
n
t
 
w
i
t
h
 
E
x
e
m
p
t
i
o
n
 
–
 
t
h
e
 
p
a
r
t
 
i
s
 
c
o
m
p
l
i
a
n
t
 
w
i
t
h
 
v
a
l
i
d
 
E
U
 
R
o
H
S
 
e
x
e
m
p
t
i
o
n
s
.
 
 
N
o
t
 
C
o
m
p
l
i
a
n
t
 
–
 
t
h
e
 
p
a
r
t
 
i
s
 
n
o
t
 
c
o
m
p
l
i
a
n
t
 
w
i
t
h
 
t
h
e
 
E
U
 
R
o
H
S
 
r
e
s
t
r
i
c
t
i
o
n
s
.
 
 
N
o
t
 
R
e
q
u
i
r
e
d
 
–
 
t
h
e
 
p
a
r
t
 
i
s
 
o
u
t
 
o
f
 
s
c
o
p
e
 
o
f
 
t
h
e
 
E
U
 
R
o
H
S
 
r
e
g
u
l
a
t
i
o
n
.
REACH(SVHC) Information – REACH status specifies whether an electronic component contains any Substances of Very High Concern (SVHC) as defined by the REACH regulation. Possible values:
 
 
C
o
m
p
l
i
a
n
t
 
–
 
t
h
i
s
 
p
a
r
t
 
c
o
n
t
a
i
n
s
 
S
V
H
C
 
a
b
o
v
e
 
t
h
e
 
t
h
r
e
s
h
o
l
d
.
 
 
N
o
t
 
C
o
m
p
l
i
a
n
t
 
–
 
t
h
i
s
 
p
a
r
t
 
d
o
e
s
 
n
o
t
 
c
o
n
t
a
i
n
 
a
n
y
 
S
V
H
C
 
a
b
o
v
e
 
t
h
e
 
t
h
r
e
s
h
o
l
d
.
 
 
N
o
t
 
R
e
q
u
i
r
e
d
 
–
 
t
h
i
s
 
p
a
r
t
 
d
o
e
s
 
n
o
t
 
r
e
q
u
i
r
e
 
R
E
A
C
H
 
S
V
H
C
 
r
e
p
o
r
t
i
n
g
.
Obsolescence Risk – the Obsolescence Risk takes into account factors such as current lifecycle status, estimated years to end of life, the supplier's obsolescence behavior in the past and more. A high obsolescence risk score means this part is not recommended for continued use or for selection in your bill of materials. Possible values:
 
 
H
i
g
h
 
R
i
s
k
 
 
M
e
d
i
u
m
 
R
i
s
k
 
 
L
o
w
 
R
i
s
k
 
 
N
/
A
Compliance Risk – the Compliance Risk takes into account this part's compliance with environmental regulations such as RoHS, REACH, China RoHS and more. It is suggested to find compliant crosses or replacements for parts that have a high compliant risk score. Possible values:
 
 
H
i
g
h
 
R
i
s
k
 
 
M
e
d
i
u
m
 
R
i
s
k
 
 
L
o
w
 
R
i
s
k
 
 
N
/
A
Market Risk – the Market Availability Risk takes into account factors such as current inventory availability from authorized distributors, shortages, lead-times and more. Possible values:
 
 
H
i
g
h
 
R
i
s
k
 
 
M
e
d
i
u
m
 
R
i
s
k
 
 
L
o
w
 
R
i
s
k
 
 
N
/
A
Technology Risk – the Technology Risk measures whether this part has newer technology upgrades available or is a legacy technology. It is suggested to find newer technology upgrades for parts with high technology risk scores. Possible values:
 
 
H
i
g
h
 
R
i
s
k
 
 
M
e
d
i
u
m
 
R
i
s
k
 
 
L
o
w
 
R
i
s
k
 
 
N
/
A
Multi-Sourcing Risk – the Multi-Sourcing Risk measures whether this part can easily be crossed to other suppliers. Certain products cannot be crossed easily due to their technology types which makes your dependency risk higher on those parts. Possible values:
 
 
H
i
g
h
 
R
i
s
k
 
 
M
e
d
i
u
m
 
R
i
s
k
 
 
L
o
w
 
R
i
s
k
 
 
N
/
A
Manufacturer Score – the Manufacturer Risk Score (a number from 0 to 100) takes into account factors such as this manufacturer's financial performance, impactful current litigations, years in business, employee count and more. A weak manufacturer status may indicate a need to find viable alternatives for its products due to potential upcoming instability in the Manufacturers business operations.
Countries of Origin – the country of manufacturing of the part as reported by the manufacturer.
Z2Data Part Score – Z2Data scores each part (with a number from 0 to 100) based on a variety of risk factors to determine the overall health of the part. The higher the score the better the part.
YTEOL – Z2Data's prediction of how long the part will remain active and in production.
### Alternatives
The list of alternatives in the **Alternatives** region of the **Details** pane in the *Manufacturer Part Search* panel is extended with the alternatives provided by Z2Data. For each found alternative, a cross type code is provided.
[![](../../../reference-pics/Pnl_MPS_Alternatives_Z2_AD24.webp?VersionId=YA0oIquLGcQD6KD9k748UVAD5KPTwFVg)](../../../reference-pics/Pnl_MPS_Alternatives_Z2_AD24.webp?VersionId=YA0oIquLGcQD6KD9k748UVAD5KPTwFVg)
Cross type codes available from Z2Data are described in the collapsible section below.
**Z2Data Cross Type Codes**
A – crosses from different manufacturers with exact Form/Fit/Function and potentially minor parametric differences.
B – crosses from different manufacturers with exact Form/Fit/Function and medium parametric differences.
C – crosses from different manufacturers with exact Form/Fit/Function and major parametric differences.
**Drop-in Same Manufacturer** – crosses or options with exact Form/Fit/Function from the same manufacturer.
## Displaying Lifecycle States from Multiple Sources
When using the Z2Data integration functionality, manufacturer part lifecycle data can be obtained from different sources – e.g., Altium Parts Provider (powered by Octopart or IHS Markit ® ) and Z2Data. Hover the cursor over the manufacturer lifecycle state/bar or use the drop-down that reflects the number of available lifecycle sources to see the lifecycle information from all sources in the tooltip when exploring manufacturer part data in the locations shown below.
| ❯ ❮ 1 Javascript ID: Z2_MultipleLC_AD24 |
|---|
| An entry in the Manufacturer Part Search panel . A part choice of a Workspace library component. A solution derived from a part choice or added as a manufacturer link in an ActiveBOM document . The supply chain data for the component selected in a schematic. |
## BOM Verification Based on Z2Data Parameters
ActiveBOM provides a range of checks based on parameters from Z2Data. You can enable or disable these checks in the *BOM Checks* dialog accessed by clicking the ![](../../../reference-pics/Pnl_Properties_DocumentOptions_ActiveBOM_Btn_BOMChecks.webp?VersionId=mqGFbd_QLgWMdo6y7gDITbbXnBbSbm8Q) button in the **BOM Checks** region of the *Properties* panel. Checks related to Z2Data are listed in the **Violations Associated with Part Choices** category of the dialog.
[![](../../../reference-pics/Pnl_Properties_ActiveBOM_BOMChecks_Dlg_BOMChecks_Z2Checks_AD24.webp?VersionId=RmuTFp21_N0NCKKPHKXosArss8s18Gk7)](../../../reference-pics/Pnl_Properties_ActiveBOM_BOMChecks_Dlg_BOMChecks_Z2Checks_AD24.webp?VersionId=RmuTFp21_N0NCKKPHKXosArss8s18Gk7)
Detected violations of enabled Z2Data checks (those with **Report Mode** set to `Report` ) have the **Error** severity level.
Refer to the
Finalizing Your BOM
page to learn more about BOM verification.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.