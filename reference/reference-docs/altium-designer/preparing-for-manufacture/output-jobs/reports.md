# Preparing Reports

_Source: https://www.altium.com/documentation/altium-designer/preparing-for-manufacture/output-jobs/reports_

A number of reports relating to the project or a specific project document can be prepared and generated for your design, including:
[Bill of Materials](/documentation/altium-designer/preparing-for-manufacture/output-jobs/bom-report-manager) – this report-type document provides an at-a-glance listing of all components required to build the product – including the bare board, which is essentially the base 'component' upon which all other parts are assembled. The BOM acts as a guide for what needs to be procured to build the product as designed. It also provides a means to calculate cost based on the required number of assembled boards in a requested spin. The data presented in the [Report Manager dialog](/documentation/altium-designer/preparing-for-manufacture/output-jobs/bom-report-manager#creating_a_bom) - used to configure the Bill of Materials report - can come from one of two sources. If there is an ActiveBOM document ( `*.BomDoc` ) associated to the design project, then this will be used as the source of the data. Otherwise, the data will be extracted from the source schematic documents for the project.
[BOM Compare](/documentation/altium-designer/activebom/finalizing-bom#comparing-the-current-bom-with-an-earlier-revision) – a report providing information regarding which components have been changed (such as added, removed, or replaced) during the release of a Workspace project.
**Manufacturing Data** – a single Excel Workbook containing data for use by harness manufacturers. The generated Workbook includes four distinct sheets: [![](../../../../reference-pics/Harness_ManufacturerData_Output1_AD26_1.webp?s23086d1763048217860)](../../../../reference-pics/Harness_ManufacturerData_Output1_AD26_1.webp?s23086d1763048217860) [![](../../../../reference-pics/Harness_ManufacturerData_Output2_AD26_1.webp?s23086d1763048217860)](../../../../reference-pics/Harness_ManufacturerData_Output2_AD26_1.webp?s23086d1763048217860) [![](../../../../reference-pics/Harness_ManufacturerData_Output3_AD26_1.webp?s23086d1763048217860)](../../../../reference-pics/Harness_ManufacturerData_Output3_AD26_1.webp?s23086d1763048217860) [![](../../../../reference-pics/Harness_ManufacturerData_Output4_AD26_1.webp?s23086d1763048217860)](../../../../reference-pics/Harness_ManufacturerData_Output4_AD26_1.webp?s23086d1763048217860) It is recommended to use the harness design project's ActiveBOM document as the source of the Manufacturing Data output. For more information about harness design, refer to the [Harness Design](/documentation/altium-designer/harness-design) page.
 
 
*
*
B
i
l
l
 
o
f
 
M
a
t
e
r
i
a
l
s
*
*
 
–
 
u
s
e
f
u
l
 
f
o
r
 
q
u
i
c
k
 
q
u
o
t
e
 
g
e
n
e
r
a
t
i
o
n
.
 
 
*
*
W
i
r
i
n
g
 
L
i
s
t
*
*
 
–
 
f
o
r
 
u
s
e
 
w
i
t
h
 
w
i
r
e
 
p
r
o
c
e
s
s
i
n
g
 
m
a
c
h
i
n
e
s
.
 
 
*
*
L
a
b
e
l
s
*
*
 
–
 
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
 
p
h
y
s
i
c
a
l
 
l
a
b
e
l
s
 
t
o
 
b
e
 
p
r
i
n
t
e
d
 
f
o
r
 
h
a
r
n
e
s
s
 
b
u
n
d
l
e
s
,
 
f
o
r
 
u
s
e
 
w
i
t
h
 
Z
e
b
r
a
 
o
r
 
o
t
h
e
r
 
p
r
i
n
t
e
r
s
.
 
 
*
*
C
o
v
e
r
i
n
g
s
*
*
 
–
 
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
 
c
o
v
e
r
i
n
g
s
 
t
o
 
b
e
 
a
p
p
l
i
e
d
 
o
v
e
r
 
h
a
r
n
e
s
s
 
b
u
n
d
l
e
s
.
[Component Cross Reference Report](/documentation/altium-designer/activebom/finalizing-bom#component_cross_reference_report) – creates a list of components, based on the schematic sheet that they are on in the design. The Bill of Materials and Component Cross Reference reports are highly configurable, through the use of a dedicated and powerful report generation engine, the interface to which is the *Report Manager* dialog. Once the content for the required report is defined and organized as required, the report can be generated - either printed, or exported into one of several file formats - CSV (Comma Delimited) ( `*.csv` ), Microsoft Excel Worksheet ( `*.xls` ; `*.xlsx` ; `*.xlt` ; `*.xltx` ), Portable Document Format ( `*.pdf` ), Tab Delimited Text ( `*.txt` ), Web Page ( `*.htm` ; `*.html` ), XML Spreadsheet ( `*.xml` ). An exported file can be saved in any nominated location. In addition, it can be opened in the relevant software application and/or added to the project after it is created. Use the **Report** command, from the *Report Manager* dialog's menus, to access the *Report Preview* dialog, with the report already loaded. Use the various controls in the window to adjust the view of the report. Click the **Print** button to launch the *Print* dialog, from where to determine what is printed and to which printing device the job is sent. The report preview can also be exported into a variety of file formats.
[Export Comments](/documentation/altium-designer/document-commenting#Comment_Export_Configuration_Dlg) – creates a PDF file with exported project document comments.
[Project History](/documentation/altium-designer/project-history) – creates a PDF file with exported project history. Configure the output using the *Project History Report Configuration* dialog in which you can set the **Period** for which the report should be exported: either the entire project history or from/to a specific (or the latest) project release. ![](http://files.doc.altium.com/sites/default/files/wiki_attachments/320541/Dlg_ProjectHistoryReportConfiguration_AD23_0.webp)
[Report Project Hierarchy](/documentation/altium-designer/schematic/multi-sheet-hierarchical-designs) – creates a list of source documents used in the project. This output has no setup options, the ASCII report is written to the specified output folder.
[Report Single Pin Nets](/documentation/altium-designer/schematic/design-validation#nets_with_only_one_pin) – creates a report listing any nets that only have one connection. This output has no setup options, the ASCII report is written to the specified output folder. A report listing all of the source schematic documents for the design, in terms of their hierarchy within the project. The file is generated directly and is in the format `<ActiveDocumentName>.REP` .
Report outputs can be added to the active Output Job file from the menu of the `[Add New Report Output]` control in the **Report Outputs** region of the file or from the **Edit » Add Report Outputs** sub-menus of the main menus.
![](../../../../reference-pics/OutJob_AddReportOutput_AD26_1.webp?s11644d1762964347173)
While OutputJob files facilitate streamlined preparation of outputs for your designs and their subsequent generation using the high-integrity project release process, report outputs for the active design can also be generated directly using the command from the main
Reports
menu of the schematic editor or the
Reports » Project Reports
sub-menu of the PCB editor.
Because the Report Manager dialog is so highly configurable, it can also be used to generate any format report that you need, such as a pick and place file that needs the data structured in a specific way to suit a certain placement machine.
All output files will be written to the output folder specified in the Output Path field, on the Options tab of the Options for Project dialog . By default, the output path is set to a sub-folder of the folder that contains the project file and has the name Project Outputs for <ProjectName> . The output path can be changed as required. In the Projects panel , the generated file(s) will be presented under the Generated\Text Documents ( .csv , .txt , .rep ) or Generated\Documents ( .xls , .pdf , .htm , .xml ) sub-folders. Bear in mind, that if a different report format is generated from the same active document, the previously generated report file will be overwritten (if it has the same filename).
If the option to Use separate folder for each output type is enabled (also on the Options tab), output will be written into a further sub-folder, named Reports (e.g. Project Outputs for <ProjectName>\Reports ). In the Projects panel, output will appear under the Generated (Reports)\Text Documents ( .csv , .txt , .rep ) or Generated (Reports)\Documents ( .xls , .pdf , .htm , .xml ) sub-folders. This allows you to generate multiple reports from the same active document, without any files being overwritten.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.