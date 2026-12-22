# Pulling Part Data from SiliconExpert

_Source: https://www.altium.com/documentation/altium-designer/components-libraries/pulling-siliconexpert-part-data_

The SiliconExpert integration provides advanced data on the manufacturer parts so you can make more informed decisions when choosing components for your designs based on additional parameters such as the estimated time until obsolescence, RoHS and REACH status, risk metrics, etc. The key capabilities of the integration are:
*Direct integration* – no need to leave your design environment since data is available in Altium Designer and [Altium 365's Web Viewer interface](/documentation/altium-365/viewers/web-viewer) .
*Comprehensive database* – SiliconExpert offers data on over a billion parts, from passives to ICs.
*Accurate and reliable data* – regular updates and strict protocols ensure you work with the most up-to-date and reliable information.
*Improved risk analysis* – risk analysis parameters aid in making more reliable strategic decisions when choosing parts.
*Providing alternatives* – the integration simplifies searching for possible part replacements by providing a ranked list of alternatives.
The SiliconExpert integration is a paid functionality. If you would like to try it, contact us using the form on the [Altium 365 SiliconExpert Integration page](https://www.altium.com/capabilities/supply-chain/siliconexpert) .
Note that after getting access to the functionality, your SiliconExpert account must be enabled on the **Admin – Extensions** page of your Altium 365 Workspace's browser interface. From here, you can also configure the visibility of data provided by SiliconExpert in parts data listings for both Altium Designer and your Altium 365 Workspace – [learn more](/documentation/altium-365/exploring-browser-based-interface#se_setup) .
If you have access to the SiliconExpert integration functionality, you can pull high-quality data provided by SiliconExpert for manufacturer parts as described below.
Data entries pulled from SiliconExpert are marked with the ![](../../../reference-pics/Icn_SiliconExpert.webp) icon.
A user must have
Paid Part Info
permission to be able to pull data from SiliconExpert. To learn more about managing permissions, refer to the
Setting Global Operation Permissions for a Workspace
page.
## Getting Advanced Part Data from SiliconExpert
The places described below allow getting data from SiliconExpert.
When the required manufacturer part is selected in the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) , click the **Get SiliconExpert Part Data** control in the parameter list region of the panel's **Details** pane. ![](../../../reference-pics/Pnl_MPS_Parameters_GetSEData_AD26.webp?s36954d1760434362912)
When [exploring a part choice for a component](/documentation/altium-designer/components-libraries/adding-supply-chain-information-component#accessing_the_part_choices_list) or a [solution in an ActiveBOM document](/documentation/altium-designer/activebom/managing-solutions) , the entry will include an additional **Parameters** control. The number in parentheses reflects the current number of manufacturer part parameters. Click the control to display a pop-up with a list of available manufacturer part parameters, then click the **Get SiliconExpert Part Data** control at the bottom of the pop-up. ![](../../../reference-pics/PartChoice_Parameters_GetSEData_AD26.webp?s12036d1760434805602) ![](../../../reference-pics/ActiveBOM_Solution_Parameters_GetSEData_AD26.webp?s17248d1760435111921)
When creating a Workspace library component from a manufacturer part search (by saving a manufacturer part from the [Manufacturer Part Search panel](/documentation/altium-designer/components-libraries/searching-manufacturer-parts) or by [searching for a manufacturer part through the Component editor in its Single Component Editing mode](/documentation/altium-designer/components-libraries/single-component-editing#CTCFAPS) ), click the **Get SiliconExpert Part Data** control on the **Parameters** tab of the *Use Component Data* dialog. ![](../../../reference-pics/Dlg_UseComponentData_Parameters_SE_AD26.webp?s13180d1760436138535)
In an ActiveBOM document, columns of data from SiliconExpert can be made visible using the [Select columns dialog](/documentation/altium-designer/activebom/creating-document#select_columns_dlg) or the [Columns tab of the Properties panel](/documentation/altium-designer/activebom/creating-document#columns_activebom) . Note that adding a SiliconExpert parameter column (except for a column of a **Lifecycle** , **YTEOL** or **RoHS Status** parameter) will pull SiliconExpert data and, hence, use the quota from your SiliconExpert package for all components listed in the ActiveBOM document. SiliconExpert data columns can be added to an ActiveBOM document of both a Workspace and non-Workspace project. [![](../../../reference-pics/ActiveBOM_SelectColumn_SE_AD24.webp)](../../../reference-pics/ActiveBOM_SelectColumn_SE_AD24.webp)
Columns of data from SiliconExpert can also be made available when:
Browsing the BOM data view for a project through Altium 365's Web Viewer interface – learn more .
Browsing the BOM Portal 's documents – learn more .
## What SiliconExpert Integration Provides
After getting data from SiliconExpert for a manufacturer part, the following is available for this part.
### Part Parameters
Parameters provided by SiliconExpert become available in the following locations:
The parameter list in the **Details** pane of the *Manufacturer Part Search* panel. [![](../../../reference-pics/Pnl_MPS_Parameters_SE_AD24.webp)](../../../reference-pics/Pnl_MPS_Parameters_SE_AD24.webp) SiliconExpert parameters are also supported in the **Selected Part Details** pane of the *Manufacturer Part Search* panel when comparing two selected parts – [show image](../../../reference-pics/Pnl_MPS_SEParameters_Compare_AD24_2.webp) .
The parameter list available by clicking the **Parameters** control in a part choice or ActiveBOM solution. ![](../../../reference-pics/PartChoice_Parameters_SE_AD24.webp) ![](../../../reference-pics/ActiveBOM_Solution_Parameters_SE_AD24.webp)
The **Parameters** tab of the *Use Component Data* dialog, from which the data can be opted to be included in the new component. [![](../../../reference-pics/Dlg_UseComponentData_Parameters_SE_AD24_5.webp)](../../../reference-pics/Dlg_UseComponentData_Parameters_SE_AD24_5.webp) Note that the following SiliconExpert parameters are not included in the **Parameters** list: **Overall Risk** **Lifecycle risk** **Lifecycle** **YTEOL** **Multi sourcing risk** **Crosses available within Part Category** **RoHS risk** **Inventory risk** **SE grade**
The corresponding data column made visible in the ActiveBOM document. [![](../../../reference-pics/ActiveBOM_Column_SE_AD24.webp)](../../../reference-pics/ActiveBOM_Column_SE_AD24.webp)
The **YTEOL** parameter can also be viewed in the following locations:
In the header of the Details pane when a manufacturer part is selected in the Manufacturer Part Search panel.
In the header of the Details pane when a component is selected in the Components panel.
In all places where part choices are presented, as well as in an ActiveBOM solution.
In the Properties panel when a component placed on a schematic sheet is selected.
| ❯ ❮ 1 Javascript ID: SE_YTEOL_AD24_4 |
|---|
| Displaying the YTEOL parameter in the Manufacturer Part Search panel. Displaying the YTEOL parameter in the Components panel and part choices. Displaying the YTEOL parameter in the Properties panel for the selected component. |
Parameters available from SiliconExpert, as well as their possible values, are described in the collapsible section below.
**Parameters Available from SiliconExpert**
## Miscellaneous
Countries of Origin – a list of countries where the last significant manufacturing process is carried out.
ECCN – Export Control Classification Number. An ECCN is an alpha-numeric classification used in the Commerce Control List to identify items for export control purposes. More information .
HTSUSA – Harmonized Tariff Schedule of the United States (HTSUS) — (USA). An organized listing of goods and their duty rates and identifying the rates of duty to be charged on them.
Last Check Date – the value of this feature would be blank while delivering the part for the first time or when a part is converted from not match to direct match but it would be filled when the part is sent in the updates deliveries after getting it delivered before once at least.
ScheduleB – an international standardized numerical method of classifying traded products. Every exported item is assigned a unique 10-digit Schedule B code.
SE grade – a measure of how popular the part is in the industry by monitoring the part search activities and part stock availability at distributors. Lifecycle status and the RoHS status are also considered. Each part is examined against some factors, and as a result, a number of points are given to it. The possible values are 1 , 2 , 3 , 4 , 5 and no value.
TARIC – TARIC [EU HTS] is designed to show the various rules applying to products when imported into the EU. This includes integrating all measures relating to EU customs tariffs such as tariff suspensions, tariff quotas, and tariff preferences, which exist for the majority of the Community’s trading partners.
UNSPSC – United Nations Standard Products and Services Code. UNSPSC is a coding system for the classification of both products and services for use throughout the global marketplace.
## Environmental - Specific Certifications
Bisphenol A (BPA) – Bisphenol A is an intermediate that is mainly used in combination with other chemicals to manufacture plastics and resins. BPA is used in polycarbonate, a high-performance transparent, rigid plastic used to make food containers, such as returnable beverage bottles, also Medical devices are a particular product category in which BPA is often found. Examples include implants, catheters, and most dental devices. Manufacturers are not permitted to use BPA in Feeding Bottles, Plastic materials and articles intended to come into contact with food. Manufacturers need to declare if manufactured from raw materials using BPA or derived from BPA and used in Medical devices and part comes into contact with a patient or patient fluids (e.g., via intravenous, inhalation, oral exposure, contact with skin, or as an implant). Main Substance Name: Bisphenol A (BPA) CAS-No: 80-05-7,27360-89-0, 28106-82-3, 37808-08-5, 137885-53-1. Possible values:
 
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
s
u
b
s
t
a
n
c
e
s
 
o
f
 
t
h
e
 
B
i
s
p
h
e
n
o
l
 
A
 
(
B
P
A
)
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
 
 
N
o
t
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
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
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
B
i
s
p
h
e
n
o
l
 
A
 
(
B
P
A
)
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
Green – restrictions on Certain Hazardous Substances outlined in RoHS as well as limits on halogens. Possible values:
 
 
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
 
n
u
m
b
e
r
 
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
 
o
f
 
t
h
e
 
S
u
b
s
t
a
n
c
e
s
 
o
n
 
C
e
r
t
a
i
n
 
H
a
z
a
r
d
o
u
s
 
S
u
b
s
t
a
n
c
e
s
 
o
u
t
l
i
n
e
d
 
i
n
 
R
o
H
S
,
 
a
s
 
w
e
l
l
 
a
s
 
l
i
m
i
t
s
 
o
n
 
h
a
l
o
g
e
n
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
o
f
 
t
h
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
o
n
 
C
e
r
t
a
i
n
 
H
a
z
a
r
d
o
u
s
 
S
u
b
s
t
a
n
c
e
s
 
o
u
t
l
i
n
e
d
 
i
n
 
R
o
H
S
,
 
a
s
 
w
e
l
l
 
a
s
 
l
i
m
i
t
s
 
o
n
 
h
a
l
o
g
e
n
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
.
Halogen Free – the halogens are five non-metallic elements found in Group 7 of the periodic table. The term "halogen" means "salt-former" and compounds containing halogens are called "salts". The Halogens are: Fluorine, Chlorine, Bromine, Iodine and Astatine. Possible values:
 
 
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
 
n
u
m
b
e
r
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
 
 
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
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
 
s
u
p
p
l
i
e
r
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
a
n
y
 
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
Lead Free – Lead Free requires that the electrical and electronic products be free of Lead. Indicates if the component contains the Lead substance and exceeds the threshold limit or not. Possible values:
 
 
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
r
o
d
u
c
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
 
o
f
 
t
h
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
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
r
o
d
u
c
t
 
c
o
n
t
a
i
n
s
 
L
e
a
d
 
s
u
b
s
t
a
n
c
e
s
,
 
m
o
r
e
 
o
f
 
t
h
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
.
 
 
U
n
k
n
o
w
n
 
–
 
S
i
l
i
c
o
n
E
x
p
e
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
 
d
e
t
e
r
m
i
n
e
 
t
h
e
 
R
o
H
S
 
s
t
a
t
u
s
 
f
o
r
 
t
h
e
 
p
a
r
t
 
a
s
 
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
 
r
e
s
p
o
n
s
e
 
i
s
 
u
n
c
l
e
a
r
 
w
i
t
h
i
n
 
t
h
e
 
d
e
c
l
a
r
a
t
i
o
n
 
s
o
u
r
c
e
 
(
C
e
r
t
i
f
i
c
a
t
e
,
 
S
t
a
t
e
m
e
n
t
,
 
w
e
b
s
i
t
e
 
a
n
n
o
u
n
c
e
m
e
n
t
,
 
e
t
c
.
)
.
## Environmental - Global Compliance
California Proposition 65 – formally known as the Safe Drinking Water and Toxic Enforcement Act of 1986. The law was intended to protect the citizens of the State of California and its drinking water resources from chemicals that are known to cause cancer, birth defects or other reproductive harm, the Proposition 65 substances list was updated on August 11, 2023, according to the OEHHA update https://oehha.ca.gov/proposition-65/proposition-65-list . Possible values:
 
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
P
r
o
p
o
s
i
t
i
o
n
 
6
5
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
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
 
–
 
s
u
p
p
l
i
e
r
 
d
e
c
l
a
r
e
s
 
t
h
e
 
c
o
m
p
l
i
a
n
c
e
 
o
f
 
P
r
o
p
o
s
i
t
i
o
n
 
6
5
 
w
h
e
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
 
w
a
r
n
i
n
g
 
l
a
b
e
l
 
o
n
 
t
h
e
 
a
f
f
e
c
t
e
d
 
p
r
o
d
u
c
t
s
 
o
r
 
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
 
c
h
e
m
i
c
a
l
 
s
u
b
s
t
a
n
c
e
 
i
n
 
t
h
e
 
P
r
o
p
 
6
5
 
l
i
s
t
.
 
 
E
x
e
m
p
t
e
d
 
–
 
b
u
s
i
n
e
s
s
e
s
 
a
r
e
 
a
l
s
o
 
e
x
e
m
p
t
 
f
r
o
m
 
t
h
e
 
w
a
r
n
i
n
g
 
r
e
q
u
i
r
e
m
e
n
t
 
a
n
d
 
d
i
s
c
h
a
r
g
e
 
p
r
o
h
i
b
i
t
i
o
n
 
f
o
r
 
p
r
o
d
u
c
t
s
 
w
h
o
s
e
 
e
x
p
o
s
u
r
e
 
l
e
v
e
l
s
 
(
s
a
f
e
 
h
a
r
b
o
r
 
l
e
v
e
l
s
)
 
a
r
e
 
s
o
 
l
o
w
 
a
s
 
t
o
 
c
r
e
a
t
e
 
n
o
 
s
i
g
n
i
f
i
c
a
n
t
 
r
i
s
k
 
o
f
 
c
a
n
c
e
r
.
 
 
N
o
t
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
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
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
P
r
o
p
o
s
i
t
i
o
n
 
6
5
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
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
 
c
o
n
t
a
i
n
s
 
a
 
c
h
e
m
i
c
a
l
 
s
u
b
s
t
a
n
c
e
 
i
n
 
P
r
o
p
 
6
5
 
l
i
s
t
 
a
b
o
v
e
 
H
a
r
b
o
r
 
L
e
v
e
l
s
 
(
N
S
R
L
/
M
A
D
L
)
 
a
n
d
 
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
o
e
s
 
n
o
t
 
p
r
o
v
i
d
e
 
t
h
i
s
 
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
 
t
h
r
o
u
g
h
 
W
a
r
n
i
n
g
 
L
a
b
e
l
 
o
n
 
t
h
e
i
r
 
p
r
o
d
u
c
t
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
 
b
u
s
i
n
e
s
s
e
s
 
a
r
e
 
o
u
t
s
i
d
e
 
C
a
l
i
f
o
r
n
i
a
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
 
s
u
p
p
l
i
e
r
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
a
n
y
 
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
China RoHS Status – administrative measure on the control of pollution caused by Electronic Information Products (EIPs) came into effect for first step in March 1, 2007. It is also called ACPEIP or China RoHS. More information . Possible values:
 
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
o
f
 
t
h
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
.
 
 
U
n
a
f
f
e
c
t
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
 
n
u
m
b
e
r
 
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
 
o
f
 
t
h
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
.
ELV – ELV stands for End of Life Vehicles, the ELV Directive (2000/53/EC) directly affects the automobile manufacturers of three and four wheel vehicles and their importers, direct suppliers, subcontractors and contract electronic and electrical manufacturers in the Member States of the EC. Its purpose is to reduce the waste in vehicles and encourage more recycling. Possible values:
 
 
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
 
n
u
m
b
e
r
 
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
 
o
f
 
t
h
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
o
f
 
t
h
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
.
EU SVHC List Version – this feature declares the REACH Version depending on ECHA. More information .
EURoHS – environmental status for the part number. Possible values:
 
 
Y
e
s
 
–
 
t
h
e
 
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
 
o
f
 
t
h
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
.
 
 
Y
e
s
 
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
 
b
u
t
 
i
s
 
s
t
i
l
l
 
c
o
m
p
l
i
a
n
t
 
b
e
c
a
u
s
e
 
i
t
 
f
a
l
l
s
 
u
n
d
e
r
 
o
n
e
 
o
f
 
t
h
e
 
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
 
–
 
t
h
e
 
p
a
r
t
 
N
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
o
f
 
t
h
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
,
 
a
n
d
 
i
t
 
d
o
e
s
n
’
t
 
f
a
l
l
 
u
n
d
e
r
 
o
n
e
 
o
f
 
t
h
e
 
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
 
s
u
p
p
l
i
e
r
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
a
n
y
 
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
 
i
s
 
o
u
t
 
o
f
 
t
h
e
 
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
 
s
c
o
p
e
,
 
l
i
k
e
 
r
e
s
e
a
r
c
h
 
a
n
d
 
d
e
v
e
l
o
p
m
e
n
t
 
p
r
o
d
u
c
t
s
.
 
 
N
/
A
 
–
 
n
o
t
 
a
p
p
l
i
c
a
b
l
e
.
Persistent Organic Pollutants (POPs) – administrative measure on the control of pollution caused by Electronic Information Products (EIPs) came into effect for first step in March 1, 2007. It is also called ACPEIP or China RoHS. Possible values:
 
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
P
e
r
s
i
s
t
e
n
t
 
O
r
g
a
n
i
c
 
P
o
l
l
u
t
a
n
t
s
 
(
P
O
P
s
)
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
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
 
–
 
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
 
m
e
e
t
s
 
t
h
e
 
d
i
r
e
c
t
i
v
e
 
O
b
l
i
g
a
t
i
o
n
 
r
e
q
u
i
r
e
m
e
n
t
s
 
i
f
 
a
 
s
u
b
s
t
a
n
c
e
 
i
s
 
p
r
o
h
i
b
i
t
e
d
,
 
R
e
l
e
a
s
e
 
R
e
d
u
c
t
i
o
n
 
P
r
o
v
i
s
i
o
n
s
,
 
w
a
s
t
e
 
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
 
p
r
o
v
i
s
i
o
n
s
,
 
e
t
c
.
 
 
N
o
t
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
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
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
P
e
r
s
i
s
t
e
n
t
 
O
r
g
a
n
i
c
 
P
o
l
l
u
t
a
n
t
s
 
(
P
O
P
s
)
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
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
 
s
u
p
p
l
i
e
r
 
d
o
e
s
 
n
o
t
 
m
e
e
t
 
t
h
e
 
d
i
r
e
c
t
i
v
e
 
O
b
l
i
g
a
t
i
o
n
 
r
e
q
u
i
r
e
m
e
n
t
s
 
i
f
 
a
 
s
u
b
s
t
a
n
c
e
 
i
s
 
p
r
o
h
i
b
i
t
e
d
,
 
R
e
l
e
a
s
e
 
R
e
d
u
c
t
i
o
n
 
P
r
o
v
i
s
i
o
n
s
,
 
w
a
s
t
e
 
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
 
p
r
o
v
i
s
i
o
n
s
,
 
e
t
c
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
 
s
u
p
p
l
i
e
r
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
a
n
y
 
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
WEEE – WEEE Directive (2012/19/EU) was published in the Official Journal of the European Union on 24 July 2012, and has already entered into force. The European Union's Waste Electronics and Electrical Equipment (WEEE) Directive places the obligation of recycling (including collection, treatment, and environmentally friendly disposal) of electrical and electronic equipment (EEE) products upon manufacturers. The goal is to reduce electronic waste, protecting human health and the environment from hazardous substances. Possible values:
 
 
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
 
i
n
 
W
E
E
E
 
s
c
o
p
e
 
a
n
d
 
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
e
c
l
a
r
e
 
h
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
c
e
 
(
p
r
o
p
e
r
 
t
r
e
a
t
m
e
n
t
 
a
n
d
 
r
e
c
y
c
l
i
n
g
 
o
f
 
E
E
E
 
a
c
c
o
r
d
i
n
g
 
t
o
 
E
u
r
o
p
e
 
u
n
i
o
n
 
W
E
E
E
 
D
i
r
e
c
t
i
v
e
 
(
2
0
1
2
/
1
9
/
E
U
)
.
 
 
E
x
e
m
p
t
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
 
i
n
 
W
E
E
E
 
s
c
o
p
e
 
b
u
t
 
T
h
e
 
P
a
r
t
 
N
u
m
b
e
r
 
i
s
 
s
o
l
d
 
a
s
 
B
2
B
 
(
b
u
s
i
n
e
s
s
-
t
o
-
b
u
s
i
n
e
s
s
)
,
 
s
o
 
i
t
 
i
s
 
e
x
e
m
p
t
e
d
 
f
r
o
m
 
W
E
E
E
 
s
c
o
p
e
 
(
p
r
o
p
e
r
 
t
r
e
a
t
m
e
n
t
 
a
n
d
 
r
e
c
y
c
l
i
n
g
 
o
f
 
E
E
E
 
a
c
c
o
r
d
i
n
g
 
t
o
 
E
u
r
o
p
e
 
u
n
i
o
n
 
W
E
E
E
 
D
i
r
e
c
t
i
v
e
 
(
2
0
1
2
/
1
9
/
E
U
)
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
 
s
u
p
p
l
i
e
r
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
a
n
y
 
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
 
 
O
u
t
 
O
f
 
S
c
o
p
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
 
o
u
t
s
i
d
e
 
t
h
e
 
W
E
E
E
 
s
c
o
p
e
 
a
s
 
i
t
s
 
p
r
o
d
u
c
t
 
l
i
n
e
 
i
s
 
n
o
t
 
a
f
f
e
c
t
e
d
 
b
y
 
E
u
r
o
p
e
 
u
n
i
o
n
 
W
E
E
E
 
D
i
r
e
c
t
i
v
e
 
(
2
0
1
2
/
1
9
/
E
U
)
.
## Environmental - Substance Restrictions
Global PFAS Assessment Status – per- and polyfluoroalkyl substances (PFAS) are a group of man-made chemicals that includes PFOA, PFOS, PFNA, PFHxS and many other chemicals. Possible values:
 
 
N
o
t
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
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
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
P
F
A
S
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
 
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
P
F
A
S
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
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
 
s
u
p
p
l
i
e
r
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
a
n
y
 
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
Inorganic phosphorus – inorganic phosphorus: compounds being used as a flame retardant in polymeric materials for almost thirty years in epoxy molding compounds, red phosphorus being most common But the application of red phosphorus migrated to epoxy, two issues arose. The first was how to convert the coagulated red phosphorus cake-like solid, which is produced after the heat-treatment of white phosphorus.into a fine powder, necessary for use in epoxy resins. The second issue was how to improve the stability of the highly reactive red phosphorus powder particles. Possible values:
 
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
I
n
o
r
g
a
n
i
c
 
p
h
o
s
p
h
o
r
u
s
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
 
 
N
o
t
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
d
o
e
s
n
’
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
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
I
n
o
r
g
a
n
i
c
 
p
h
o
s
p
h
o
r
u
s
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
ODC – ODC (Ozone Depleting Chemicals) is the list of substances banned by EPA used to describe various chemicals that deplete the ozone layer of our atmosphere.
 
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
O
D
C
 
(
O
z
o
n
e
 
D
e
p
l
e
t
i
n
g
 
C
h
e
m
i
c
a
l
s
)
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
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
 
s
u
p
p
l
i
e
r
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
a
n
y
 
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
 
d
o
e
s
 
n
o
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
 
M
o
n
t
r
e
a
l
 
P
r
o
t
o
c
o
l
 
a
n
d
 
R
e
g
u
l
a
t
i
o
n
 
(
E
U
)
 
2
0
1
7
/
6
0
5
 
f
o
r
 
O
z
o
n
e
 
D
e
p
l
e
t
i
n
g
 
S
u
b
s
t
a
n
c
e
s
 
(
O
D
S
)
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
 
–
 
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
e
c
l
a
r
e
s
 
c
o
m
p
l
i
a
n
c
e
 
w
i
t
h
 
M
o
n
t
r
e
a
l
 
P
r
o
t
o
c
o
l
 
a
n
d
 
R
e
g
u
l
a
t
i
o
n
 
(
E
U
)
 
2
0
1
7
/
6
0
5
 
f
o
r
 
O
z
o
n
e
 
D
e
p
l
e
t
i
n
g
 
S
u
b
s
t
a
n
c
e
s
 
(
O
D
S
)
.
 
 
N
o
t
 
A
f
f
e
c
t
e
d
 
–
 
t
h
e
 
P
a
r
t
 
N
u
m
b
e
r
 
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
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
O
D
C
 
(
O
z
o
n
e
 
D
e
p
l
e
t
i
n
g
 
C
h
e
m
i
c
a
l
s
)
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
PFOA – the abbreviation PFOA is used as a group name for perfluorooctanoic acid and its salts. PFOA Its primary use is to help manufacture high performance, heat- and chemical-resistant materials known as fluoropolymers. The Fluoropolymers are high-performance plastic materials used in harsh chemical and high-temperature environments, primarily in performance critical applications in defense-related industries and in automotive, aerospace, electronics and telecommunications. Possible values:
 
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
P
F
O
A
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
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
 
s
u
p
p
l
i
e
r
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
a
n
y
 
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
 
 
N
o
t
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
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
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
P
F
O
A
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
PFOS (EU Directive 2006/122/EC) – EU Directive 76/769/EEC, amended by Commission Decision 2006/122/EC, relating to restrictions on the marketing and use of PFOS substances as constituents in certain preparations, products and articles placed on the EU market above below threshold level. Substances or constituents of preparations in concentration equal to or higher than 0.005% , In semi-finished products and articles at a level of 0.1% and In textiles or coated materials in at a level of 1pg/m2. Possible values:
 
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
P
P
F
O
S
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
 
 
N
o
t
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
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
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
P
F
O
S
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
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
 
–
 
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
'
s
 
p
a
r
t
 
m
e
e
t
s
 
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
m
e
n
t
s
 
o
f
 
t
h
e
 
E
U
 
D
i
r
e
c
t
i
v
e
 
2
0
0
6
/
1
2
2
/
E
C
 
o
n
 
P
F
O
S
 
a
n
d
 
h
a
s
 
a
 
c
e
r
t
i
f
i
c
a
t
e
 
o
f
 
c
o
m
p
l
i
a
n
c
e
 
(
C
O
C
)
 
t
o
 
v
e
r
i
f
y
 
t
h
i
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
 
s
u
p
p
l
i
e
r
'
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
 
m
e
e
t
 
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
m
e
n
t
s
 
o
f
 
t
h
e
 
E
U
 
D
i
r
e
c
t
i
v
e
 
2
0
0
6
/
1
2
2
/
E
C
 
o
n
 
P
F
O
S
 
 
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
 
s
u
p
p
l
i
e
r
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
a
n
y
 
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
Phthalates – Directive 2005/84/EC defines restrictions for six specific phthalates and prohibits the placing on the market any toys and childcare articles which contain these phthalates above the limits specified. Possible values:
 
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
t
h
e
 
o
n
e
 
o
r
 
m
o
r
e
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
P
h
t
h
a
l
a
t
e
s
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
 
 
N
o
t
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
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
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
P
h
t
h
a
l
a
t
e
s
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
Rare Earth Element Information – rare earth elements are a group of seventeen chemical elements that occur together in the periodic table. The group consists of yttrium and the 15 lanthanide elements (lanthanum, cerium, praseodymium, neodymium, promethium, samarium, europium, gadolinium, terbium, dysprosium, holmium, erbium, thulium, ytterbium, and lutetium). Scandium is found in most rare earth element deposits and is sometimes classified as a rare earth element. Possible values:
 
 
R
a
r
e
 
E
a
r
t
h
 
F
r
e
e
 
–
 
t
h
e
 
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
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
R
a
r
e
 
E
a
r
t
h
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
 
 
C
o
n
t
a
i
n
 
R
a
r
e
 
E
a
r
t
h
 
E
l
e
m
e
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
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
R
a
r
e
 
E
a
r
t
h
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
TSCA – the Toxic Substances Control Act (TSCA) is a United States law, passed by the United States Congress in 1976 and administered by the United States Environmental Protection Agency (EPA), that regulates the introduction of new or already existing chemicals. Possible values:
 
 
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
 
s
u
p
p
l
i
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
a
t
 
i
t
 
c
o
m
p
l
i
e
s
 
w
i
t
h
 
t
h
e
 
T
S
C
A
 
D
e
c
l
a
r
a
t
i
o
n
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
 
s
u
p
p
l
i
e
r
 
d
o
e
s
 
n
o
t
 
m
e
e
t
 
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
m
e
n
t
s
 
o
f
 
T
S
C
A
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
 
s
u
p
p
l
i
e
r
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
a
n
y
 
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
## Environmental - RoHS and REACH Compliance
**REACH Contains SVHC** – determines if the product contains any substance found in the REACH list. Possible values:
 
 
Y
e
s
 
 
N
o
 
 
N
/
A
**REACH Restriction (Annex XVII)** – restriction is a tool for protecting human health and the environment from the risks posed by chemicals. Restrictions usually limit or ban the manufacture, placing on the market or use of a substance. In some cases, a restriction may set out specific conditions such as technical measures or labelling requirements. Possible values:
 
 
*
*
C
o
m
p
l
i
a
n
t
*
*
 
–
 
t
h
e
 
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
/
u
s
e
 
R
E
A
C
H
 
R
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
u
b
s
t
a
n
c
e
s
 
a
s
 
l
i
s
t
e
d
 
a
n
d
 
d
e
s
c
r
i
b
e
d
 
i
n
 
t
h
e
 
c
o
n
d
i
t
i
o
n
s
 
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
i
o
n
 
i
n
 
A
n
n
e
x
 
X
V
I
I
.
 
 
*
*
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
*
*
 
–
 
t
h
e
 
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
 
c
o
n
t
a
i
n
s
/
u
s
e
 
R
E
A
C
H
 
R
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
u
b
s
t
a
n
c
e
s
 
a
s
 
l
i
s
t
e
d
 
a
n
d
 
d
e
s
c
r
i
b
e
d
 
i
n
 
t
h
e
 
c
o
n
d
i
t
i
o
n
s
 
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
i
o
n
 
i
n
 
A
n
n
e
x
 
X
V
I
I
.
 
 
*
*
A
f
f
e
c
t
e
d
*
*
 
–
 
t
h
e
 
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
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
o
f
 
t
h
e
 
R
E
A
C
H
 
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
u
b
s
t
a
n
c
e
 
b
a
s
e
d
 
o
n
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
 
 
*
*
N
o
t
 
A
f
f
e
c
t
e
d
*
*
 
–
 
t
h
e
 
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
 
o
f
 
t
h
e
 
R
E
A
C
H
 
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
u
b
s
t
a
n
c
e
s
 
b
a
s
e
d
 
o
n
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
 
 
*
*
U
n
k
n
o
w
n
*
*
 
–
 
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
o
e
s
 
n
o
t
 
h
a
v
e
 
a
n
y
 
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
**REACH SVHC Exceeds Threshold Limit** – determines if SVHC substance exceeds the threshold limit. Possible values:
 
 
Y
e
s
 
 
N
o
 
 
N
/
A
**REACH(SVHC) Information** – indicates whether the product contains one or more of the REACH Restriction (Annex VII) substances Based on the FMD. Possible values:
 
 
A
f
f
e
c
t
e
d
 
–
 
t
h
e
 
p
r
o
d
u
c
t
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
o
f
 
t
h
e
 
R
E
A
C
H
 
R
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
 
(
A
n
n
e
x
 
V
I
I
)
 
s
u
b
s
t
a
n
c
e
s
 
B
a
s
e
d
 
o
n
 
t
h
e
 
F
M
D
.
 
 
U
n
a
f
f
e
c
t
e
d
 
–
 
t
h
e
 
p
r
o
d
u
c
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
 
o
f
 
t
h
e
 
R
E
A
C
H
 
R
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
 
(
A
n
n
e
x
 
V
I
I
)
 
s
u
b
s
t
a
n
c
e
s
 
b
a
s
e
d
 
o
n
 
t
h
e
 
F
M
D
.
 
 
U
n
k
n
o
w
n
 
–
 
S
i
l
i
c
o
n
E
x
p
e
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
 
d
e
t
e
r
m
i
n
e
 
t
h
e
 
R
E
A
C
H
 
R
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
t
a
t
u
s
 
f
o
r
 
t
h
e
 
p
a
r
t
 
a
s
 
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
e
c
l
a
r
a
t
i
o
n
 
s
o
u
r
c
e
 
i
s
 
n
o
t
 
c
l
e
a
r
 
(
e
.
g
.
,
 
C
e
r
t
i
f
i
c
a
t
e
,
 
S
t
a
t
e
m
e
n
t
,
 
o
r
 
W
e
b
s
i
t
e
 
a
n
n
o
u
n
c
e
m
e
n
t
)
.
**RoHS Exemption** – indicates whether the part claims RoHS exemption or not.
**RoHS Status** – environmental status for the part number. Possible values:
 
 
Y
e
s
 
–
 
t
h
e
 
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
 
o
f
 
t
h
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
.
 
 
Y
e
s
 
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
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
o
f
 
t
h
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
,
 
b
u
t
 
i
s
 
s
t
i
l
l
 
c
o
m
p
l
i
a
n
t
 
b
e
c
a
u
s
e
 
i
t
 
f
a
l
l
s
 
u
n
d
e
r
 
o
n
e
 
o
f
 
t
h
e
 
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
 
–
 
t
h
e
 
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
 
o
n
e
 
o
r
 
m
o
r
e
 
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
 
s
u
b
s
t
a
n
c
e
s
 
a
b
o
v
e
 
t
h
e
 
o
f
f
i
c
i
a
l
 
m
a
x
i
m
u
m
 
c
o
n
c
e
n
t
r
a
t
i
o
n
 
v
a
l
u
e
 
a
n
d
 
n
o
t
 
u
n
d
e
r
 
a
n
y
 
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
 
 
U
n
k
n
o
w
n
 
–
 
S
i
l
i
c
o
n
E
x
p
e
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
 
d
e
t
e
r
m
i
n
e
 
R
o
H
S
 
s
t
a
t
u
s
 
f
o
r
 
t
h
e
 
p
a
r
t
 
a
s
 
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
 
r
e
s
p
o
n
s
e
 
i
s
 
n
o
t
 
c
l
e
a
r
 
w
i
t
h
i
n
 
t
h
e
 
d
e
c
l
a
r
a
t
i
o
n
 
s
o
u
r
c
e
 
(
e
.
g
.
,
 
C
e
r
t
i
f
i
c
a
t
e
,
 
S
t
a
t
e
m
e
n
t
,
 
o
r
 
W
e
b
s
i
t
e
 
a
n
n
o
u
n
c
e
m
e
n
t
)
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
 
t
h
e
 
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
 
s
c
o
p
e
,
 
l
i
k
e
 
r
e
s
e
a
r
c
h
 
a
n
d
 
d
e
v
e
l
o
p
m
e
n
t
 
p
r
o
d
u
c
t
s
.
 
 
n
u
l
l
 
–
 
S
i
l
i
c
o
n
E
x
p
e
r
t
 
d
o
e
s
 
n
o
t
 
y
e
t
 
c
o
v
e
r
 
t
h
e
 
R
o
H
S
 
d
a
t
a
 
o
f
 
t
h
e
 
g
i
v
e
n
 
p
a
r
t
.
 
I
t
 
m
a
y
 
b
e
 
u
n
d
e
r
 
d
a
t
a
 
d
e
v
e
l
o
p
m
e
n
t
,
 
a
n
d
 
t
h
e
 
c
u
s
t
o
m
e
r
 
c
a
n
 
r
e
q
u
e
s
t
 
S
i
l
i
c
o
n
E
x
p
e
r
t
 
t
o
 
s
c
r
u
b
 
t
h
i
s
 
d
a
t
a
.
**RoHS Version** – the version that the supplier is compliant with. Possible values:
 
 
2
0
0
2
/
9
5
/
E
C
 
 
2
0
1
1
/
6
5
/
E
U
 
 
2
0
1
5
/
8
6
3
## General Compliance - Automotive Industry
AEC Number – AEC qualification Number.
AEC Qualified – AEC qualified is the confirmation that the PN is Passed AEC tests. Possible values:
 
 
Y
e
s
 
 
N
o
Automotive – refers to that part undergo rigorous testing to make sure they can withstand the harshest vehicular environment so it can used in Automotive applications or not. Possible values:
 
 
Y
e
s
 
 
N
o
## General Compliance - Other Standards
AD-DSL – the AD-DSL is a list of substances subject to supplier substance reporting in the aerospace and defense supply chain. More information . Possible values:
 
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
A
D
-
D
S
L
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
 
 
N
o
t
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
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
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
A
D
-
D
S
L
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
IEC 62474 – the IEC 62474: International Standard provides for the electronic exchange of material composition data and also provides requirements for material declarations. The IEC 62474 standard was published on March 22, 2012 and is available for purchase at the IEC Webstore. Possible values:
 
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
I
E
C
 
6
2
4
7
4
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
 
 
N
o
t
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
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
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
I
E
C
 
6
2
4
7
4
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
NAS411 – the Aerospace Industries Association (AIA) developed National Aerospace Standard (NAS) 411, Hazardous Materials Management Program (HMMP) as an industry standard addressing HAZMAT management. Possible values:
 
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
c
o
n
t
a
i
n
s
 
o
n
e
 
o
r
 
m
o
r
e
 
s
u
b
s
t
a
n
c
e
s
 
o
f
 
t
h
e
 
N
A
S
4
1
1
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
 
 
N
o
t
 
A
f
f
e
c
t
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
 
n
u
m
b
e
r
 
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
 
s
u
b
s
t
a
n
c
e
 
o
f
 
t
h
e
 
N
A
S
4
1
1
 
l
i
s
t
 
b
a
s
e
d
 
o
n
 
t
h
e
 
c
h
e
m
i
c
a
l
 
d
a
t
a
.
PPAP – stands for Production part approval process report is intended as an industry guideline that details the specific reports and documentation necessary to gain part approval in the automotive industry. Possible values:
 
 
Y
e
s
 
 
N
o
 
 
U
n
k
n
o
w
n
## Overall Risk Assessment
Overall Risk – calculated based on the risk grades that resulted from some market and technology factors in reference to SiliconExpert’s component database and data sources. Possible values:
 
 
L
o
w
 
(
w
h
e
n
 
t
h
e
 
O
v
e
r
a
l
l
 
R
i
s
k
 
P
e
r
c
e
n
t
a
g
e
 
i
s
 
0
 
–
 
5
0
%
)
 
 
M
e
d
i
u
m
 
(
w
h
e
n
 
t
h
e
 
O
v
e
r
a
l
l
 
R
i
s
k
 
P
e
r
c
e
n
t
a
g
e
 
i
s
 
5
0
 
–
 
7
0
 
%
)
 
 
H
i
g
h
 
(
w
h
e
n
 
t
h
e
 
O
v
e
r
a
l
l
 
R
i
s
k
 
P
e
r
c
e
n
t
a
g
e
 
i
s
 
7
0
 
–
 
1
0
0
%
)
Overall Risk Percentage – the overall risk expressed as a percentage, from 0 to 100%.
## Lifecycle Risk Information
Estimated EOL Date – Obsolescence Date = Prediction Year (The Current Year) + Estimated Years to End of Life
Lifecycle – part status in the market. Possible values:
 
 
P
r
e
l
i
m
i
n
a
r
y
 
–
 
n
e
w
l
y
 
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
 
t
o
 
t
h
e
 
m
a
r
k
e
t
 
a
n
d
 
n
o
t
 
y
e
t
 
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
 
–
 
i
n
 
f
u
l
l
 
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
 
b
y
 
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
;
 
7
0
%
 
c
o
n
f
i
d
e
n
c
e
 
l
e
v
e
l
,
 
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
 
b
y
 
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
 
b
u
t
 
d
o
e
s
 
n
o
t
 
e
x
i
s
t
 
i
n
 
t
h
e
 
d
a
t
a
s
h
e
e
t
.
 
 
N
R
N
D
 
–
 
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
 
(
D
e
c
l
i
n
e
 
S
t
a
g
e
)
.
 
 
L
T
B
 
–
 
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
 
(
P
h
a
s
e
-
o
u
t
 
S
t
a
g
e
)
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
 
b
y
 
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
.
 
 
A
f
t
e
r
m
a
r
k
e
t
 
–
 
p
a
r
t
 
i
s
 
a
v
a
i
l
a
b
l
e
 
a
t
 
a
f
t
e
r
m
a
r
k
e
t
 
d
i
s
t
r
i
b
u
t
o
r
s
.
 
 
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
 
–
 
p
a
r
t
 
s
t
a
t
u
s
 
i
s
 
u
n
k
n
o
w
n
.
 
 
C
u
s
t
o
m
 
–
 
c
u
s
t
o
m
 
p
a
r
t
s
.
Lifecycle Risk – estimated Lifecycle Risk. Possible values:
 
 
L
o
w
 
–
 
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
 
a
n
d
 
Y
T
E
O
L
 
e
s
t
i
m
a
t
e
 
s
h
o
w
s
 
t
h
e
 
p
a
r
t
 
i
s
 
g
o
o
d
 
f
o
r
 
f
u
t
u
r
e
 
d
e
s
i
g
n
s
.
 
 
M
e
d
i
u
m
 
–
 
t
h
e
 
f
u
t
u
r
e
 
a
v
a
i
l
a
b
i
l
i
t
y
 
o
f
 
t
h
e
 
p
a
r
t
 
s
h
o
u
l
d
 
b
e
 
c
h
e
c
k
e
d
 
w
i
t
h
 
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
,
 
e
s
p
e
c
i
a
l
l
y
 
i
f
 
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
t
e
n
d
e
d
 
t
o
 
b
e
 
u
s
e
d
 
i
n
 
n
e
w
 
d
e
s
i
g
n
s
.
 
 
H
i
g
h
 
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
 
a
n
 
i
s
s
u
e
 
i
n
 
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
;
 
t
h
e
 
p
a
r
t
 
l
e
a
v
e
s
 
M
a
t
u
r
i
t
y
 
S
t
a
g
e
,
 
s
t
a
t
u
s
 
i
s
 
N
R
N
D
,
 
L
T
B
 
o
r
 
O
b
s
o
l
e
t
e
;
 
e
s
t
i
m
a
t
e
d
 
Y
T
E
O
L
 
a
r
e
 
u
s
u
a
l
l
y
 
b
e
t
w
e
e
n
 
0
 
t
o
 
1
 
y
e
a
r
,
 
m
a
y
 
i
n
c
r
e
a
s
e
 
a
c
c
o
r
d
i
n
g
 
t
o
 
L
T
B
 
O
p
p
o
r
t
u
n
i
t
y
.
 
 
U
n
k
n
o
w
n
LTB Date – the last time buy date of the part number.
Obsolescence – the predicted obsolescence year.
Part Lifecycle Stage – lifecycle stage of the part, assigned to the part in reference to the market status of the part and EIA-724 Lifecycle Curve. Possible values:
 
 
I
n
t
r
o
d
u
c
t
i
o
n
 
–
 
n
e
w
l
y
 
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
 
t
o
 
t
h
e
 
m
a
r
k
e
t
 
a
n
d
 
n
o
t
 
y
e
t
 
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
 
 
G
r
o
w
t
h
 
–
 
t
h
e
 
p
r
o
d
u
c
t
 
h
a
s
 
b
e
e
n
 
s
u
c
c
e
s
s
f
u
l
l
y
 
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
 
i
n
t
o
 
t
h
e
 
t
a
r
g
e
t
 
m
a
r
k
e
t
.
 
I
n
 
f
u
l
l
 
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
 
b
y
 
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
.
 
 
M
a
t
u
r
e
 
–
 
i
n
 
f
u
l
l
 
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
 
b
y
 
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
.
 
A
s
 
t
h
e
 
p
r
o
d
u
c
t
 
g
r
o
w
s
 
f
u
r
t
h
e
r
 
t
h
r
o
u
g
h
 
r
e
s
e
a
r
c
h
 
a
n
d
 
c
u
s
t
o
m
e
r
 
f
e
e
d
b
a
c
k
,
 
i
t
 
e
n
t
e
r
s
 
t
h
e
 
m
a
t
u
r
i
t
y
 
s
t
a
g
e
.
 
I
n
 
t
h
e
 
m
a
t
u
r
i
t
y
 
s
t
a
g
e
,
 
t
h
e
 
p
r
o
d
u
c
t
 
h
a
s
 
b
e
c
o
m
e
 
i
t
s
 
b
e
s
t
 
v
e
r
s
i
o
n
 
a
n
d
 
e
n
j
o
y
s
 
p
e
a
k
 
m
a
r
k
e
t
 
p
e
n
e
t
r
a
t
i
o
n
.
 
T
h
e
 
d
e
m
a
n
d
 
p
l
a
t
e
a
u
s
 
a
n
d
 
t
h
e
 
p
r
o
d
u
c
t
 
s
a
l
e
s
 
i
n
c
r
e
a
s
e
 
a
t
 
a
 
s
l
o
w
e
r
 
r
a
t
e
 
t
h
a
n
 
t
h
e
 
g
r
o
w
t
h
 
s
t
a
g
e
.
 
 
D
e
c
l
i
n
e
 
–
 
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
.
 
 
P
h
a
s
e
-
o
u
t
 
–
 
l
a
s
t
 
t
i
m
e
 
b
u
y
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
 
b
y
 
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
.
 
 
D
i
s
c
o
n
t
i
n
u
e
d
 
–
 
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
 
b
y
 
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
.
YTEOL – estimated number of years till obsolescence.
## Multisourcing Risk
Crosses Available Within Part Category – this indicates whether or not this product category typically contains crosses. Please note that some parts may not carry crosses even though the product category may be crossable. Possible values:
 
 
Y
E
S
 
–
 
i
t
 
h
a
s
 
c
r
o
s
s
e
s
 
u
n
d
e
r
 
t
h
e
 
s
a
m
e
 
p
a
r
t
 
c
a
t
e
g
o
r
y
.
 
 
N
O
 
–
 
i
t
 
h
a
s
 
n
o
 
c
r
o
s
s
e
s
 
u
n
d
e
r
 
t
h
e
 
s
a
m
e
 
p
a
r
t
 
c
a
t
e
g
o
r
y
.
Multi Sourcing Risk – risk based on Crosses availability. Possible values:
 
 
L
o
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
 
m
o
r
e
 
t
h
a
n
 
o
n
e
 
(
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
)
 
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
 
f
r
o
m
 
o
t
h
e
r
 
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
s
.
 
 
M
e
d
i
u
m
 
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
 
o
n
e
 
a
v
a
i
l
a
b
l
e
 
(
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
)
 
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
 
f
r
o
m
 
o
t
h
e
r
 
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
s
 
o
r
 
b
e
l
o
n
g
s
 
t
o
 
a
 
p
r
o
d
u
c
t
 
c
a
t
e
g
o
r
y
 
t
h
a
t
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
i
d
e
n
t
i
f
i
e
d
 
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
’
s
 
r
e
c
i
p
e
 
(
d
o
e
s
 
n
o
t
 
h
a
v
e
 
c
r
o
s
s
e
s
 
c
r
i
t
e
r
i
a
)
.
 
 
H
i
g
h
 
–
 
t
h
e
 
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
 
h
a
v
e
 
a
v
a
i
l
a
b
l
e
 
(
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
)
 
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
s
 
f
r
o
m
 
o
t
h
e
r
 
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
s
.
 
 
U
n
k
n
o
w
n
## Compliance Risk
Conflict Mineral – determine whether minerals contained in supplier articles/products are. Possible values:
 
 
D
R
C
 
C
o
n
f
l
i
c
t
 
F
r
e
e
 
–
 
c
o
m
p
a
n
y
’
s
 
p
r
o
d
u
c
t
s
 
d
o
 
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
 
c
o
n
f
l
i
c
t
 
m
i
n
e
r
a
l
s
 
b
a
s
e
d
 
o
n
 
p
r
o
v
i
d
e
d
 
d
o
c
u
m
e
n
t
s
 
o
r
 
p
r
o
v
e
d
 
t
h
a
t
 
m
i
n
e
r
a
l
s
 
u
s
e
d
 
d
o
 
N
O
T
 
f
i
n
a
n
c
e
 
n
o
r
 
b
e
n
e
f
i
t
 
a
r
m
e
d
 
g
r
o
u
p
s
 
i
n
 
t
h
o
s
e
 
c
o
u
n
t
r
i
e
s
 
b
a
s
e
d
 
o
n
 
s
m
e
l
t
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
 
 
D
R
C
 
C
o
n
f
l
i
c
t
 
U
n
d
e
t
e
r
m
i
n
a
b
l
e
 
–
 
c
o
m
p
a
n
y
 
h
a
s
 
i
n
s
u
f
f
i
c
i
e
n
t
 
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
 
t
o
 
t
r
a
c
e
 
o
r
i
g
i
n
 
o
f
 
m
i
n
e
r
a
l
s
 
i
n
 
q
u
e
s
t
i
o
n
 
o
r
 
i
f
 
i
t
 
f
i
n
a
n
c
e
s
 
o
r
 
b
e
n
e
f
i
t
s
 
a
r
m
e
d
 
g
r
o
u
p
s
 
i
n
 
t
h
o
s
e
 
c
o
u
n
t
r
i
e
s
.
 
 
N
o
t
 
D
R
C
 
C
o
n
f
l
i
c
t
 
F
r
e
e
 
–
 
t
h
e
r
e
 
i
s
 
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
,
 
o
r
 
r
e
a
s
o
n
 
t
o
 
b
e
l
i
e
v
e
,
 
a
 
c
o
m
p
o
n
e
n
t
 
c
o
n
t
a
i
n
s
 
c
o
n
f
l
i
c
t
 
m
i
n
e
r
a
l
s
.
 
T
h
i
s
 
i
s
 
b
a
s
e
d
 
o
n
 
C
M
R
T
 
t
e
m
p
l
a
t
e
,
 
o
r
 
a
n
y
 
o
t
h
e
r
 
c
e
r
t
i
f
i
c
a
t
e
/
d
o
c
u
m
e
n
t
 
r
e
l
e
a
s
e
d
 
b
y
 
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
,
 
o
r
 
R
M
I
 
e
v
a
l
u
a
t
i
o
n
/
a
u
d
i
t
i
n
g
 
 
N
o
t
 
A
f
f
e
c
t
e
d
 
–
 
c
o
m
p
a
n
y
’
s
 
p
r
o
d
u
c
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
 
r
e
l
e
v
a
n
t
 
m
i
n
e
r
a
l
s
 
i
n
 
q
u
e
s
t
i
o
n
,
 
b
u
t
 
t
h
e
i
r
 
p
r
o
d
u
c
t
s
 
m
a
y
 
c
o
n
t
a
i
n
 
i
n
 
t
h
e
 
f
u
t
u
r
e
.
 
 
O
u
t
 
o
f
 
S
c
o
p
e
 
–
 
t
h
e
 
c
o
m
p
a
n
y
’
s
 
b
u
s
i
n
e
s
s
 
n
o
t
 
r
e
l
a
t
e
d
 
t
o
 
c
o
n
f
l
i
c
t
 
m
i
n
e
r
a
l
s
 
(
s
o
f
t
w
a
r
e
,
 
n
o
n
-
m
e
t
a
l
s
,
 
d
i
s
t
r
i
b
u
t
o
r
s
,
 
P
r
i
v
a
t
e
 
c
o
m
p
a
n
i
e
s
,
 
e
t
c
.
)
 
o
r
 
c
o
m
p
a
n
y
’
s
 
p
r
o
d
u
c
t
s
 
d
o
 
N
O
T
 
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
 
r
e
l
e
v
a
n
t
 
m
i
n
e
r
a
l
s
 
i
n
 
q
u
e
s
t
i
o
n
 
a
n
d
 
t
h
e
i
r
 
p
r
o
d
u
c
t
s
 
w
i
l
l
 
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
 
t
h
e
m
 
i
n
 
t
h
e
 
f
u
t
u
r
e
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
 
s
u
p
p
l
i
e
r
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
a
n
y
 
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
RoHS Risk – risk based on ROHS availability. Possible values:
 
 
L
o
w
 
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
s
.
 
 
M
e
d
i
u
m
 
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
 
w
i
t
h
 
a
 
v
a
l
i
d
 
e
x
p
i
r
a
t
i
o
n
 
d
a
t
e
 
o
r
 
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
 
b
u
t
 
s
t
i
l
l
 
h
a
s
 
a
n
 
a
v
a
i
l
a
b
l
e
 
(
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
)
 
c
o
m
p
l
i
a
n
t
 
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
 
f
r
o
m
 
t
h
e
 
s
a
m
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
.
 
 
H
i
g
h
 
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
s
 
a
n
d
 
d
o
e
s
 
n
o
t
 
h
a
v
e
 
a
 
c
o
m
p
l
i
a
n
t
 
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
 
f
r
o
m
 
t
h
e
 
s
a
m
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
.
## Inventory Risk
Inventory risk – risk based on the availability of the part in the authorized distributors inventories. Possible values:
 
 
L
o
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
 
n
o
t
 
b
e
e
n
 
c
a
r
r
i
e
d
 
u
n
d
e
r
 
a
n
y
 
a
u
t
h
o
r
i
z
e
d
 
d
i
s
t
r
i
b
u
t
o
r
 
i
n
v
e
n
t
o
r
i
e
s
 
w
i
t
h
i
n
 
t
h
e
 
l
a
s
t
 
3
 
m
o
n
t
h
s
 
o
r
 
c
a
r
r
i
e
d
 
w
i
t
h
 
q
u
a
n
t
i
t
i
e
s
 
e
q
u
a
l
 
t
o
 
z
e
r
o
.
 
 
M
e
d
i
u
m
 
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
 
c
a
r
r
i
e
d
 
u
n
d
e
r
 
o
n
e
 
a
u
t
h
o
r
i
z
e
d
 
d
i
s
t
r
i
b
u
t
o
r
 
w
i
t
h
i
n
 
t
h
e
 
l
a
s
t
 
3
 
m
o
n
t
h
s
.
 
 
H
i
g
h
 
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
 
c
a
r
r
i
e
d
 
u
n
d
e
r
 
m
o
r
e
 
t
h
a
n
 
o
n
e
 
a
u
t
h
o
r
i
z
e
d
 
d
i
s
t
r
i
b
u
t
o
r
 
w
i
t
h
i
n
 
t
h
e
 
l
a
s
t
 
3
 
m
o
n
t
h
s
.
Other Sources – the count of manufacturers offering a cross reference part.
## Military Specifications
FSC – Federal Stock Class (FSC) which indicates to first 4 digits from NSN and divided into the NATO Supply Group (digits 1 & 2) and NATO Supply Class (digits 3 & 4).
Military Part Number – describes the government part designation which is the part designation as assigned in the governing specification document. The format and any coded meanings to the part designation are identified and explained in the specification.
Military Specification – the name of the document that describes the essential technical requirements for purchased materiel that is military unique or substantially modified commercial items.
**Military Taxonomy** – is referring to the title for Performance specification (General Specification). SE collects military taxonomy depending on the DLA site [https://www.dla.mil/](https://www.dla.mil/) Military taxonomy is created from two sections: Sample part number: H-143A/A1C Military Taxonomy : Earphone Elements> EARPHONE ELEMENT,HIGH AND LOW-ALTITUDE, H-143/AIC AND LOW-ALTITUDE, WATER-IMMERSIBLE, H-143A/AIC To get QPL (MIL-PRF-25670) title From DLA site [https://landandmaritimeapps.dla.mil/Programs/QmlQpl/](https://landandmaritimeapps.dla.mil/Programs/QmlQpl/) To get Military Specification (MIL-PRF-25670/2) title From DLA site [https://landandmaritimeapps.dla.mil/programs/milspec/DocSearch.aspx](https://landandmaritimeapps.dla.mil/programs/milspec/DocSearch.aspx)
 
 
1
s
t
 
s
e
c
t
i
o
n
 
f
r
o
m
 
Q
P
L
 
 
2
n
d
 
s
e
c
t
i
o
n
 
f
r
o
m
 
M
i
l
i
t
a
r
y
 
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
NSN – national stock number 13-digit numeric coding system used to define and identify the North Atlantic Treaty Organization (NATO) military supply equipment. Also known in the USA as the National Stock Number.
Vendor Part Number – a vendor part designation is the vendor’s internally assigned designation or part number for a specific item, whether manufactured, assembled, or repackaged and added to the QPL for reference only.
#### 'Free' Parameters
The **Lifecycle** , **YTEOL** and **RoHS Status** parameters are presented by default in the *Manufacturer Part Search* panel and all places where part choices are presented, as well as in an ActiveBOM solution. Therefore, there is no need to request data for this part (and hence, use the quota from your SiliconExpert package) to access these 'free' parameters.
### Compliance Datasheets
Some SiliconExpert parameters support references to SiliconExpert compliance datasheets in various places where SiliconExpert data can be accessed, including the *Manufacturer Part Search* panel, part choices, ActiveBOM documents ( `*.BomDoc` ) and generated BOM outputs (in PDF or Excel format).
| ❯ ❮ 1 Javascript ID: SE_ComplianceDatasheets_AD24_4 |
|---|
| An example of accessing a compliance datasheet from the Manufacturer Part Search panel. An example of accessing a compliance datasheet from an ActiveBOM document. An example of accessing a compliance datasheet from a generated BOM output in PDF format. |
### Product Change Notice Data
The Product Change Notice (PCN) data provided by SiliconExpert is available from the *Manufacturer Part Search* panel and all places where part choices can be accessed, as well as in an ActiveBOM solution. By default, the latest PCN data is shown. Use the **Historical Details** control to open the *Product Change Notice Historical Details* dialog, where details on previous PCNs can be browsed.
| ❯ ❮ 1 Javascript ID: SE_PCN_AD24 |
|---|
| Access the latest and historical PCNs from the Manufacturer Part Search panel. Access the latest and historical PCNs from a part choice (the Components panel is shown here as an example). |
### Alternatives
The list of alternatives in the **Alternatives** region of the **Details** pane in the *Manufacturer Part Search* panel is extended with the alternatives provided by SiliconExpert. For each found alternative, a cross type code is provided.
[![](../../../reference-pics/Pnl_MPS_Alternatives_SE_AD24.webp)](../../../reference-pics/Pnl_MPS_Alternatives_SE_AD24.webp)
Cross type codes available from SiliconExpert are described in the collapsible section below.
**SiliconExpert Cross Type Codes**
A – pin to pin drop in replacement with exact electrical features.
A/U – pin to pin drop in replacement, but the crossed device has better performance in specific key parameters.
A/D – pin to pin drop in replacement, but the original device has better performance in specific key parameters.
B – pin to pin compatible with minor electrical differences and/or minor package dimensions and also, it may have a combination of upgrade and downgrade specific features.
B/U – pin to pin compatible with minor electrical differences and/or minor package dimensions, but the crossed device has better performance in specific key parameters.
B/D – pin to pin compatible with minor electrical differences and/or minor package dimensions, but the original device has better performance in specific key parameters.
C – pin to pin compatible with major electrical differences and also it may have a combination of upgrade and downgrade specific features.
C/U – pin to pin compatible with major electrical differences, but the crossed device has better performance in specific key parameters.
C/D – pin to pin compatible with major electrical differences, but the original device has better performance in specific key parameters.
D – the two devices have similar functionality with a different package and/or pinout.
F/D – the crossed device has the same functionality with a smaller number of logic cells.
F/U – the crossed device has the same functionality with a larger number of logic cells.
F – the crossed device has the same functionality.
S – supplier recommended alternate, does not match parametric cross criteria.
SF – similar functionality alternate with difference in electrical, package, or pinout.
### Component Datasheets
Component datasheets provided by SiliconExpert can be accessed from Altium Designer as follows:
The *Manufacturer Part Search* panel lists a datasheet from SiliconExpert in the **Datasheets** region when the manufacturer part is selected. [![](../../../reference-pics/Pnl_MPS_SEDatasheet_AD24_5.webp)](../../../reference-pics/Pnl_MPS_SEDatasheet_AD24_5.webp)
The **Datasheet** button in part choices and solutions in ActiveBOM opens a datasheet from SiliconExpert. [![](../../../reference-pics/Pnl_Components_PartChoices_SEDatasheet_AD24_5.webp)](../../../reference-pics/Pnl_Components_PartChoices_SEDatasheet_AD24_5.webp)
Component datasheets provided by SiliconExpert are presented by default. Therefore, there is no need to request SiliconExpert data for a part (and hence, use the quota from your SiliconExpert package) to access a SiliconExpert datasheet for it.
## Displaying Lifecycle States from Multiple Sources
When using the SiliconExpert integration functionality, manufacturer part lifecycle data can be obtained from different sources – e.g., Altium Parts Provider (powered by Octopart or IHS Markit®) and SiliconExpert. Hover the cursor over the manufacturer lifecycle state/bar or use the drop-down that reflects the number of available lifecycle sources to see the lifecycle information from all sources in the tooltip when exploring manufacturer part data in the locations shown below.
| ❯ ❮ 1 Javascript ID: SE_MultipleLC_AD24 |
|---|
| An entry in the Manufacturer Part Search panel. A part choice of a Workspace library component. A solution derived from a part choice or added as a manufacturer link in an ActiveBOM document. The supply chain data for the component selected in a schematic. |
## BOM Verification Based on SiliconExpert Parameters
ActiveBOM provides a range of checks based on parameters from SiliconExpert. You can enable or disable these checks in the *BOM Checks* dialog accessed by clicking the ![](../../../reference-pics/Pnl_Properties_DocumentOptions_ActiveBOM_Btn_BOMChecks.webp) button in the **BOM Checks** region of the *Properties* panel. Checks related to SiliconExpert are listed in the **Violations Associated with Part Choices** category of the dialog.
[![](../../../reference-pics/Pnl_Properties_ActiveBOM_BOMChecks_Dlg_BOMChecks_SEChecks_AD24.webp)](../../../reference-pics/Pnl_Properties_ActiveBOM_BOMChecks_Dlg_BOMChecks_SEChecks_AD24.webp)
Reporting levels of detected violations for enabled SiliconExpert checks (those with **Report Mode** set to `Report` ) are defined by settings of the SiliconExpert Integration app configured through the connected Workspace's browser interface.
Refer to the
Finalizing Your BOM
page to learn more about BOM verification.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.