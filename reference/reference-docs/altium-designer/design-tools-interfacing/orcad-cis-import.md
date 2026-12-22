# Importing a Library from OrCAD CIS

_Source: https://www.altium.com/documentation/altium-designer/design-tools-interfacing/orcad-cis-import_

Supporting the need to work with database component libraries from OrCAD ® CIS ™ , Altium Designer’s [Import Wizard](/documentation/altium-designer/design-tools-interfacing#import_wizard) provides a flexible, automated OrCAD CIS library conversion option to create an equivalent Altium Designer [Database Library](/documentation/altium-designer/components-libraries/database-libraries) and the associated schematic/PCB libraries.
Using a connectivity system that is not unlike OrCAD’s Component Information System (CIS), an Altium Designer Database Library hosts links to component data in an ODBC Compliant data source, such as a company component database. The records in the centralized database reference the source models (symbols, footprints, etc.,) and parameters for sets of company ratified components.
An Altium Designer Database Library provides library-based links to those component definitions, which allows database-sourced company components to be placed directly into designs that are in turn synchronized back the data source.
The elementary database link mapping file for OrCAD CIS is a CIS Configuration file ( `*.dbc` ), which is processed by the *Import Wizard* to create a corresponding Altium Designer Database Library structure ( `*.DBLib` ). The associated OrCAD library files ( `*.olb` , `*.llb` ), which are essentially the linked sources of component symbols and footprints, are also handled by the importer to create Altium Designer Library files ( `*.SchLib` , `*.PcbLib` ).
To access OrCAD CIS import capabilities in Altium Designer, the **OrCAD** feature must be enabled for your installation of Altium Designer. This feature is enabled in Altium Designer by default. It can be enabled/disabled after installation.
For more information about changing installed core functionality, refer to the *Installing & Managing* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/installing-develop#changing_installed_core_functionality_after_installation) , [Altium Designer Agile](/documentation/altium-designer/installation-management/installing-agile#changing_installed_core_functionality_after_installation) , [Altium Designer](/documentation/altium-designer/installation-management/installing#changing_installed_core_functionality_after_installation) ).
## Importing OrCAD CIS Files
The OrCAD CIS design file importer is available through Altium Designer's *Import Wizard* ( **File » Import Wizard** ) by selecting the **Orcad CIS Configuration Files and Libraries** option on the Wizard's **Select Type of Files to Import** page. The Wizard provides options for nominating the main component database, the source OrCAD CIS Configuration and library files, and the target Altium Designer Database Library.
[![](../../../reference-pics/OrCAD_CIS_AD19.webp)](../../../reference-pics/OrCAD_CIS_AD19.webp)
Altium Designer currently only supports OrCAD CIS .DBC files in binary format.
Directly opening an OrCAD CIS file (
*.dbc
,
*.olb
,
*.llb
) in Altium Designer (
File » Open
) will activate the Import Wizard with that file already specified for import.
**Import Wizard - Orcad CIS Configuration Files and Libraries**
## Orcad CIS Configuration Files and Libraries
Altium Designer currently only supports OrCAD CIS .DBC files in binary format.
[![](../../../reference-pics/Orcad_CIS_21_3.webp)](../../../reference-pics/Orcad_CIS_21_3.webp)
**Locating the Database**
![](../../../reference-pics/Orcad_CIS2_AD181.webp)
Use the **Browse Folder** icon to search for and select the location of your OrCAD database. Your database will be opened in a read-only state in order to validate the mappings between parameter names and tables/columns.
**Locating Configuration Files**
![](../../../reference-pics/Orcad_CIS3_AD181.webp)
This page of the Wizard is used to specify the location of your CIS Config file. Use the **Browse Folder** icon to search for and select the **CIS Config File** . Use the **Database Library Browse Folder** icon to specify the location you want the database library document to be saved.
**Locating OrCAD Libraries**
![](../../../reference-pics/Orcad_CIS4_AD181_2.webp?s81054d1750849974670)
Use this page of the Wizard to specify the OrCAD schematic and/or PCB libraries that are referenced by the database. The libraries will be converted into Altium Designer libraries and saved in the **Destination Folder** specified.
Click **Add** to open the *Select Library Path* dialog to select the desired library path.
![Use the Select Library Path dialog to specify the desired path.](../../../reference-pics/Select_Library_Path_181.webp)
Use the *Select Library Path* dialog to specify the desired path.
Browse Folder icon - click to search for and select the library path that holds the desired OrCAD source schematic and/or PCB library files.
Include sub-folders in search - enable to include sub-folders in the search.
Filter - use the drop-down to filter the search by file types:
 
 
<
A
n
y
 
O
r
c
a
d
 
L
i
b
r
a
r
i
e
s
>
 
-
 
s
e
l
e
c
t
 
t
o
 
f
i
n
d
 
a
n
y
 
O
r
C
A
D
 
l
i
b
r
a
r
i
e
s
.
 
 
S
c
h
e
m
a
t
i
c
 
L
i
b
r
a
r
i
e
s
 
(
*
.
O
L
B
)
 
-
 
s
e
l
e
c
t
 
t
o
 
f
i
n
d
 
o
n
l
y
 
O
r
C
A
D
 
s
c
h
e
m
a
t
i
c
 
l
i
b
r
a
r
i
e
s
.
 
 
F
o
o
t
p
r
i
n
t
 
L
i
b
r
a
r
i
e
s
 
(
*
.
L
L
B
)
 
-
 
s
e
l
e
c
t
 
t
o
 
f
i
n
d
 
o
n
l
y
 
O
r
C
A
D
 
f
o
o
t
p
r
i
n
t
 
l
i
b
r
a
r
i
e
s
.
Library files found within the specified path will populate the Wizard page as shown below.
![](../../../reference-pics/Orcad_CIS5_AD181_2.webp?s174544d1750849990973)
Click **Remove** to delete selected files. Click **Clear** to delete all files.
**Closing the Wizard**
![](../../../reference-pics/Orcad_Designs11_AD181.webp)
Click **Finish** to close the Wizard. The Database Library ( `*.DBLib` ) that was generated during the import process will open.
OrCAD CIS files translate as follows:
OrCAD OLB (schematic library) files will be translated into Altium Designer schematic library files ( *.SchLib ).
OrCAD LLB (PCB library) files will be translated into Altium Designer PCB library files ( *.PcbLib ).
### File Processing
The *Import Wizard* translates or processes OrCAD CIS library-based files as follows:
The OrCAD CIS Configuration File ( *.dbc ), which defines the link to the external component database and includes the database field-to-design parameter mapping information, is interpreted to create an Altium Designer Database Library file ( *.DBLib ).
OrCAD CIS files translate as follows:
 
 
O
r
C
A
D
 
O
L
B
 
(
s
c
h
e
m
a
t
i
c
 
l
i
b
r
a
r
y
)
 
f
i
l
e
s
 
w
i
l
l
 
b
e
 
t
r
a
n
s
l
a
t
e
d
 
i
n
t
o
 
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
 
s
c
h
e
m
a
t
i
c
 
l
i
b
r
a
r
y
 
f
i
l
e
s
 
(
 
*
.
S
c
h
L
i
b
 
)
.
 
 
O
r
C
A
D
 
L
L
B
 
(
P
C
B
 
l
i
b
r
a
r
y
)
 
f
i
l
e
s
 
w
i
l
l
 
b
e
 
t
r
a
n
s
l
a
t
e
d
 
i
n
t
o
 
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
 
P
C
B
 
l
i
b
r
a
r
y
 
f
i
l
e
s
 
(
 
*
.
P
c
b
L
i
b
 
)
.
The final result is that the OrCAD CIS linking structure that accesses data fields in the external component database (such as a Microsoft ® Access ™ `*.mdb` file) is replicated in the Altium Designer Database Library (DBLib). Also, the OrCAD library files that are used as sources for component symbols and models are converted to Altium Designer library files, which then become the symbol/model sources for the new DBLib database field mapping.
### Using the Wizard
Altium Designer’s Import Wizard steps you through the processes of nominating the range of source and target files for the OrCAD CIS translation.
Ensure that you choose the **Orcad CIS Configuration File and Libraries** option as the type of files to import in the Wizard’s **Select Type of Files to Import** page then use the subsequent pages to specify:
The location of the external database – typically, your ODBC-compliant company component database.
The location of the OrCAD CIS Configuration file.
The location of the target DBLib file, which will be created or added to in the final Wizard steps.
The OrCAD Schematic and/or PCB libraries referenced by the external database.
![](../../../reference-pics/OrCAD_CIS_DatabaseandConfigFiles_AD19_2.webp?s288214d1750850007696)
Note that the external database and OrCAD source files are not altered (written to) during the import process since the Wizard simply reads the data to create the new database linking structure.
## Database Library Document
When the *Import Wizard* steps are complete, the specified Database Library file will be made active in Altium Designer.
The library document can be reviewed and edited if necessary. Relevant notes are:
The Import Wizard automatically adds a library search path to the DBLib file that points to the nominated directory that contains the translated library files.
The defined lookup key determines the data relationship between the external database and the DBLib parameters (or properties, in OrCAD terms). If necessary, the key lookup field/parameter pair can be changed in the Field Settings region by selecting an alternative relationship from the drop-down menus.
Once the initial review and/or editing is complete, the DBLib file must be saved.
When used as a source library in Altium Designer, components placed from the active Database Library will draw the mapped parameter and symbol/model data from the external database.
Use the **Update From Libraries** command to update a placed component in response to changes made in the external component database or the associated source libraries ( **Tools » Update From Libraries** ). To update the component’s parameters from the source database, select **Tools » Update Parameters From Database** .
See [Updating Schematic Components From Libraries](/documentation/altium-designer/schematic/updating-components-database-file-based-libraries#updating-schematic-components-from-libraries) for information on library updates.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.