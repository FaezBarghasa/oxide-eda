# Creating a Simulation Model

_Source: https://www.altium.com/documentation/altium-designer/circuit-simulation/creating-simulation-model_

In order to simulate a circuit design using Altium Designer's Mixed-Signal Circuit Simulator, all components in the circuit need to be simulation-ready – that is, they each need to have a linked simulation model.
The type of model and how it is obtained will largely depend on the component and, to some extent, on the personal preference of the designer. Many device manufacturers supply simulation models corresponding to the devices they manufacture. Typically, it's as simple as downloading the required model file and hooking it up to the schematic component. Learn more about [Adding Simulation Models to the Design](/documentation/altium-designer/circuit-simulation/verifying-preparing-project#adding_simulation_models_to_the_design) .
Some models may need to be written from scratch – for example, using the hierarchical sub-circuit syntax to create the required sub-circuit model file (*.ckt).
## Creating a New Simulation Model
Some models are provided by manufacturers and suppliers as downloadable text files. Sometimes the model detail is presented as text on a browser page instead of a download file; in this situation, you can create a new model file in Altium Designer and copy/paste the content from the browser page into your new model file. Use the relevant command in the **File » New » Mixed Simulation** sub-menu, as shown below.
[![Commands to create a new, empty model file.](../../../reference-pics/Simulation_File_New.webp?VersionId=9_xiy9lwLsQV.fn2AHcI2YLPdjUH5.dp)](../../../reference-pics/Simulation_File_New.webp?VersionId=9_xiy9lwLsQV.fn2AHcI2YLPdjUH5.dp)
Commands to create a new, empty model file.
To determine the correct type of model ( `*.MDL` , `*.CKT` , etc), review the text content of the model.
You can then Copy / Paste the model file information into the model editor.
![Example text content of a simulation model.](../../../reference-pics/Simulation_NewModel.webp?VersionId=PjmKr8NG5vyYeyDktU18dSYTr5su8Dhk)
Example text content of a simulation model.
Use of currents through inductances is supported in a functional source value expression.
The initial condition directive ( .IC ) is supported within a subcircuit.
To simulate repeated bursts of transients, you can use the `EXP` function in independent sources with the following parameters: `EXP(V1 V2 Td1 Tau1 Td2 Tau2 Tpulse Npulse Tburst )` , where:
 
 
T
p
u
l
s
e
 
–
 
p
u
l
s
e
 
p
e
r
i
o
d
 
 
N
p
u
l
s
e
 
–
 
t
h
e
 
n
u
m
b
e
r
 
o
f
 
p
u
l
s
e
s
 
p
e
r
 
b
u
r
s
t
 
 
T
b
u
r
s
t
 
–
 
t
h
e
 
r
e
p
e
a
t
 
b
u
r
s
t
 
p
e
r
i
o
d
Output currents for P-channel transistors (BJT, JFET, MOSFET, MESFET) are treated as inflow currents, making them consistent with N-channel transistors.
When creating a model based on another model, you can now use the `AKO` model keyword. In the example shown below, model `QP` has all the same parameters as model `QP350` , except that `BF` is changed and `VA` is set. `.MODEL QP350 PNP(IS=1.4E-15 BF=70 CJE=.012P CJC=.06P RE=20 RB=350 RC=200)` `.MODEL QP AKO:QP350 PNP(BF=150 VA=100)` Error detection is applied when using the `AKO` syntax, in cases where the model definition involves infinite recursion ( [show image](../../../reference-pics/Dlg_SIMModel_AKO_InfRecursion_AD24_3.webp) ) or a missing base model ( [show image](../../../reference-pics/Dlg_SIMModel_AKO_MissingBaseModel_AD24_3.webp) ).
## Creating a Workspace Simulation Model
Altium Designer, in conjunction with a connected Workspace, caters for the ability to create and manage Workspace Simulation Models. Once a Workspace Simulation Models model has been created, it can be used in the creation of one or more Workspace Components.
While Workspace Simulation Models are created automatically when you add a simulation model file to a component being defined in the [Component Editor in its Single Component Editing mode](/documentation/altium-designer/components-libraries/single-component-editing) and then save that component to your Workspace, you can also create Workspace Simulation Models directly within the Workspace as described below.
1. Open the *Components* panel and enable visibility of models by clicking the ![](../../../reference-pics/AD-But_LibraryManagement.webp) button at the top of the panel and selecting **Models** . [![Enable visibility of Models in the Components panel](../../../reference-pics/Pnl_Components_EnableModels_AD23.webp?VersionId=HNSChRI9ybmIGKkBiN1D0M6ICGN7wLcL)](../../../reference-pics/Pnl_Components_EnableModels_AD23.webp?VersionId=HNSChRI9ybmIGKkBiN1D0M6ICGN7wLcL)
Enable visibility of **Models** in the *Components* panel
2. Browse to the **Simulations** category and select **Create Component** from the ![](../../../reference-pics/AD-But_LibraryManagement.webp) button menu. [![Browse to simulation models in the Components panel and select the command to create a new model](../../../reference-pics/Pnl_Components_SimulationModels_AD23.webp?VersionId=sIWAzDPDUr1KyAOgPUScTWJN9yKDYv35)](../../../reference-pics/Pnl_Components_SimulationModels_AD23.webp?VersionId=sIWAzDPDUr1KyAOgPUScTWJN9yKDYv35) [![](../../../reference-pics/Pnl_Components_Simulations_CreateComponent_AD23.webp?VersionId=jX7OtPAdy.0DCRr4xyeMhPDj7JXQiIJZ)](../../../reference-pics/Pnl_Components_Simulations_CreateComponent_AD23.webp?VersionId=jX7OtPAdy.0DCRr4xyeMhPDj7JXQiIJZ)
Browse to simulation models in the *Components* panel and select the command to create a new model
3. In the *Create New Item* dialog that opens, enter the required information, make sure that the **Open for editing after creation** option is enabled and click **OK** . The Workspace Simulation Models will be created and the temporary SimModel Editor will open, presenting a `.SimModel` document as the active document in the design space. This document will be named according to the Item-Revision, in the format: `<Item><Revision>.SimModel` (e.g., `SIM-001-0001-1.SimModel` ). [![Example of editing the initial revision of a Workspace Simulation Model – the temporary SimModel Editor provides the document with which to define your simulation model.](../../../reference-pics/SimulationModels_DirectEditingEx_AD21_8.webp?VersionId=AxmFzuuO07SHy5bY8XZj5yRX9edDhj4S)](../../../reference-pics/SimulationModels_DirectEditingEx_AD21_8.webp?VersionId=AxmFzuuO07SHy5bY8XZj5yRX9edDhj4S)
Example of editing the initial revision of a Workspace Simulation Model – the temporary SimModel Editor provides the document with which to define your simulation model.
4. Use the document to define the Workspace Simulation Model as required. For more information on doing this, see Defining the Simulation Model .
5. Save the model to the Workspace using the Save to Server control to the right of the simulation model's entry within the Projects panel. The Edit Revision dialog will appear, in which you can change Name, Description, and add release notes as required. The document and editor will close after the save.
6. The document containing the source simulation model definition, `*.SimModel` , will be stored in the revision of the Workspace Simulation Model. The simulation model will be presented in the *Components* panel, in the **Simulations** category. [![A saved Workspace Simulation Model in the Components panel](../../../reference-pics/Pnl_Components_Simulations_Saved_AD23.webp?VersionId=l3kbFo4Ai6SEPhQcptbLLregW7FfFrqY)](../../../reference-pics/Pnl_Components_Simulations_Saved_AD23.webp?VersionId=l3kbFo4Ai6SEPhQcptbLLregW7FfFrqY)
A saved Workspace Simulation Model in the *Components* panel The saved data stored in the Workspace consists of the model definition in the `.SimModel` file, as well as any referenced `.mdl` or `.ckt` file. In the [Explorer panel](/documentation/altium-designer/connected-workspace#explorer_panel) , switch to the **Preview** aspect view tab, then click on a referenced file to view a preview of its content. Model-level parameters will also be presented, where applicable. [![Browse the saved Workspace Simulation Model in the Explorer panel. Switch to the Preview aspect view tab to see the saved data.](../../../reference-pics/DwaCWS_SimulationModels_Saved_AD21_8.webp?VersionId=KMkQOC3.khiR8Sn2IqOFjep7.iYKt6y_)](../../../reference-pics/DwaCWS_SimulationModels_Saved_AD21_8.webp?VersionId=KMkQOC3.khiR8Sn2IqOFjep7.iYKt6y_)
Browse the saved Workspace Simulation Model in the *Explorer* panel. Switch to the **Preview** aspect view tab to see the saved data.
A saved Workspace Simulation Model can then be linked to a Workspace Component when defining the component in the Component Editor in its [Single Component Editing](/documentation/altium-designer/components-libraries/single-component-editing#adding_model_links) or [Batch Component Editing](/documentation/altium-designer/components-libraries/batch-component-editing#ML) mode.
From a designer's perspective, a Workspace Component gathers together all information needed to represent that component across all design domains, within a single entity. It could therefore be thought of as a container in this respect – a 'bucket' into which all domain models and parametric information is stored. In terms of its representation in the various domains, a Workspace Component doesn't contain the Workspace domain models themselves, but rather links to these models. These links are specified when defining the component.
Workspace Simulation Models can also be created in the Workspace as part of importing existing, older generation (SchLib, PcbLib, IntLib, DbLib, SVNDbLib) component libraries. The interface to this process – the Library Importer – presents an intuitive flow that takes initial selected libraries, and imports them to your Workspace. Learn more about the Library Importer .
### Defining the Simulation Model
The information required to define the model in a SimModel file is as follows:
**Model Name** – use this field to specify the name of the model. When saved back into the Workspace, this entry will be used as the Simulation Model Item Revision's **Name** . This must be the name, as it appears in any referenced model or subcircuit file. When referencing an MDL file, the name must be that appearing in the `.MODEL` line of the model's definition. Consider a model for a diode with the following definition: `.MODEL 1N4002 D(IS=2.55E-9 RS=0.042 N=1.75 TT=5.76E-6 CJO=1.85E-11 + VJ=0.75 M=0.333 BV=100 IBV=1E-5 )` The model name here is `1N4002` . This is the name that must be entered into the **Model Name** field. When referencing a CKT file, the name must be that appearing in the `.SUBCKT` line of the model's definition. Consider a model for a fuse with the following definition: `.SUBCKT FUSE 1 2 PARAMS: CURRENT=1 RESISTANCE=1m SW1 1 2 3 0 SMOD OFF BNLV 3 0 V=(abs(v(1,2)))`
`.MODEL SMOD SW (VT=\{(CURRENT*RESISTANCE)\} RON=1g ROFF=\{RESISTANCE\})`
`.ENDS FUSE` The model name here is `FUSE` . This is the name that must be entered into the **Model Name** field.
Model File – for a model that has been defined using a .mdl or .ckt file, use the Browse button to nominate the required file from an available library.
Description – enter a description of the model, for example its purpose. When saved back into the Workspace, this entry will be used as the simulation model revision's Description .
Parameters – model-level parameters for the model (see Model-Level Parameters ).
Model Preview – read-only display of the content of the referenced .mdl or .ckt file.
### Model-Level Parameters
Where applicable, model-level parameters can be defined directly within the SimModel file, since they are naturally part of a model's definition. The **Parameters** region of the document will automatically populate with parameters applicable to the chosen model. Parameter values can be edited through the in-place editing - click on the **Parameter Value** field associated with a parameter in the list and enter the required value directly.
For the built-in SPICE3f5, supported PSpice, and subcircuit model kinds, the available parameters will automatically be listed in the
Parameters
region.
![Define parameters for the model as part of its definition – directly using in-place editing.](../../../reference-pics/SimulationModels_ModelLevelParametersEx_AD21_8.webp?VersionId=BsECGJwQh66.YdxIomIq9yFKEtvye99W)
Define parameters for the model as part of its definition – directly using in-place editing.
When a simulation-ready component is placed in a design, a simulation parameter can have a different value at the component-level, to that for the same parameter at the model-level. When the netlist is generated, the component-level parameter will have priority. Component-level parameters are naturally defined as part of that component. For more detail, see
Creating a New Workspace Library Component
.
### Editing a Workspace Simulation Model
At any stage, you can come back to any Workspace Simulation Model and edit it directly. Select the **Simulations** category in the [Components panel](/documentation/altium-designer/schematic/searching-placing-components) (the **Models** option must be enabled in the panel's ![](../../../reference-pics/AD-But_LibraryManagement.webp) menu for accessing this category), right-click on the entry for a simulation model and choose the **Edit** command from the context menu. Once again, the temporary editor will open, with the file (containing the source simulation model definition) contained in the Workspace Simulation Model, opened for editing. Make changes as required, then save the document into the next revision of the Workspace Simulation Model.
When you make a change to a Workspace simulation model, the moment you save that change into a new revision of the model, any Workspace components that use that model will become effectively out of date, still using the previous revision. In most cases, you will no doubt want to re-save those Workspace components, with the respective model links updated to use the latest revisions available. To streamline this process, a Workspace, in conjunction with Altium Designer, facilitates the ability to update parent components – at the point of re-saving a Workspace simulation model – after having made any modifications to that model through the direct editing feature.
For more information about updating parent components when saving a domain model, refer to the [Creating & Editing Content](/documentation/altium-designer/connected-workspace/items/creating-editing-content#updating_parent_components_when_saving_a_domain_model) page.
## Generating SimModel Files
SimModel files can be generated from the active schematic library document or database library document using the **Tools » Generate SimModel Files** command.
This feature is only available for standard Database Libraries (DbLibs). SimModel files cannot be generated from SVN Database Libraries (SVNDbLibs).
Only components in currently-enabled tables will be considered when generating SimModel files.
After launching the command, the *Generate SimModel Files* dialog will appear. Each SimModel file (and constituent simulation model definition) is created based on the simulation model link for a schematic component in the active schematic library (or the simulation information for a component record in the active database library). Use the controls in the dialog to configure generation of one or more SimModel files as required. By default, a sub-folder named `Sim Models` will be created. Change this naming to something more suitable as required. If the nominated folder exists, it will be the one used; if not, it will be created.
![The Generate SimModel Files dialog](../../../reference-pics/Generate_SimModel_Files_AD18.webp?VersionId=MaRZGHnm8Iq72qLlJK7FOgm9x6fvctfu)
The *Generate SimModel Files* dialog
After defining options as required, click **OK** . Generation will proceed and a confirmation dialog will appear when the process is complete, stating how many SimModel files were generated. Any referenced `.mdl` , `.ckt` , or `.scb` files will also be stored alongside the SimModel files.
A generated SimModel file itself can then be used to create a new revision of a Simulation Model Item in your connected Workspace. Open a SimModel file and use the
File » Save to Server
command to choose a planned item revision of a Simulation Model Item in your Workspace (or create one on the fly) via the
Choose Planned Item Revision
dialog that opens.
If migrating from an Integrated Library, the source schematic libraries (SchLib) can be obtained by opening the IntLib in Altium Designer, and electing to extract the source libraries. When generating SimModel files from a Database Library, only components in currently enabled tables will be considered.
SimModel file naming depends on the source library type:
Schematic Library - each SimModel file is named using the name of the simulation model. Where multiple schematic components include the same simulation model implementation (same named simulation model), only a single SimModel file will be generated, using that name.
Database Library - each SimModel file is named using the name of the simulation model, as specified in the Sim Model Name field for a component record. Where multiple component records (across enabled tables) include the same simulation model implementation (same entry in the Sim Model Name field) only a single SimModel file will be generated, using that name.
## SPICE Model Wizard
Certain analog device models built-in to SPICE provide for an associated model file ( `*.mdl` ) in which to parameterically define advanced behavioral characteristics (e.g. Semiconductor Resistor, Diode, BJT). Creation of this model file by hand and then linking it manually to the required schematic component can be quite laborious. The *SPICE Model Wizard* facilitates this task. Using the Wizard, the characteristics of such a device can be defined based on user-acquired data. The parameters – entered either directly or extracted from supplied data – are automatically written to a model file and that file linked to the nominated schematic component.
The *SPICE Model Wizard* provides a convenient, semi-automated solution to creating and linking a SPICE simulation model for a range of analog devices – devices that are built-in to SPICE, and that require a linked model file ( `*.mdl` ). The behavioral characteristics of the model are defined based on information you supply to the Wizard. The extent of this information depends on the device type you wish to create a model for – ranging from the simple entry of model parameters, to the entry of device data obtained from a manufacturer's datasheet or by measurements gained from the physical device itself.
The following sections discuss the use of the Wizard – from access to verification.
### Accessing the Wizard
The Wizard is accessed from the schematic symbol editor by choosing the **Tools » XSpice Model Wizard** command from the main menus.
[![The initial page of the SPICE Model Wizard](../../../reference-pics/Dlg_SpiceModelWizard_Welcome_AD23.webp?VersionId=uJ.1Xbv4vAvVY6qUAQdKo6AA0SKEywye)](../../../reference-pics/Dlg_SpiceModelWizard_Welcome_AD23.webp?VersionId=uJ.1Xbv4vAvVY6qUAQdKo6AA0SKEywye)
The initial page of the *SPICE Model Wizard*
On the two subsequent pages of the Wizard, you will be able to choose:
Which particular device you wish to model, from the list of supported device types.
Whether to add the subsequently-generated SPICE model to an existing component in the library document or to a new component that is created by the Wizard and added to that document.
The SPICE Model Wizard is essentially a collection of wizards – one per device model supported.
### Supported Device Types
The Wizard can be used to create SPICE models for the following analog device types:
Diode
Semiconductor Capacitor
Semiconductor Resistor
Current-Controlled Switch
Voltage-Controlled Switch
Bipolar Junction Transistor
Lossy Transmission Line
Uniform Distributed RC Transmission Line
### Naming the Model
One of the most important steps as you follow the pages of the Wizard is to provide a name for the model you are creating. In fact, you will not be able to proceed to the parameter definition stage of the Wizard until you have entered a name.
After creation, this name will appear in the **Model Name** field of the *Sim Model* dialog. The model file itself is also created using this name ( `<ModelName>.mdl` ). When using the Wizard to add a model to a new library component, the name specified for the model will be used to name the component also.
When naming the model, you also have the option to enter a short description for it. This could be the function of the model (e.g., `Semiconductor Resistor` ), or a more specific reference to a value or configuration (e.g., `NPN BJT` ).
### Characteristics to be Modeled
After giving the model a name, you will proceed to one or more pages dealing with the characteristics to be modeled. The model types supported by the Wizard can be categorized into the following two groups:
Those models requiring direct entry of values for various model parameters. For further information, see the Device Models Created by Direct Parameter Entry section.
A parameter specified in the model file for a device will override its default value (inherent to the SPICE engine).
Those models requiring the entry of data from which to extract the parameters that define the chosen device characteristics. The data entered is obtained either by direct measurement results from the physical device, or from a manufacturer's datasheet. For further information, see the Device Models Created by Parameter Extraction from Data section.
Only parameters definable within a model file are considered by the Wizard. Any parameters that are definable at the component level for a device should be addressed using the
Parameters
tab of the
Sim Model
dialog, once the Wizard has finished creating the model file.
### Generating the Model
After defining the required data/parameters, the Wizard will display the generated model. This is the content that will be saved to the MDL file.
[![Previewing the generated model file content.](../../../reference-pics/Dlg_SpiceModelWizard_ModelPreview_AD23.webp?VersionId=syEW.P8otSAY2Op7X5EZCq1zYwakhU0k)](../../../reference-pics/Dlg_SpiceModelWizard_ModelPreview_AD23.webp?VersionId=syEW.P8otSAY2Op7X5EZCq1zYwakhU0k)
Previewing the generated model file content.
Editing of the model can be carried out directly on this page, giving you the utmost control over model specification.
Once you are satisfied with the model definition, click **Next** to pass to the end of the Wizard. Clicking **Finish** will allow you to save the model. Use the *Save SPICE Model File* dialog to determine where the resulting MDL file should be saved. By default, the file will be saved to the same directory as the schematic library document. You can also change the name of the file at this stage, should you wish.
If you have requested the model be attached to a new component, that component will be created and added to the library document.
Although the model is linked automatically to the component – new or existing – you should make a habit of verifying the mapping of schematic component pins to pins of the model. Access the
Sim Model
dialog for the attached model and check the pin mapping in the
Pin Mapping
region of the dialog – making any changes if required. Define the values of any additional parameters available for the model – on the
Parameters
tab of the dialog – as required.
### Device Models Created by Direct Parameter Entry
For the following device models, the Wizard does not extract parameter information from entered data. Rather, the models are created based on direct entry of values for their associated parameters. When entering parameter values, there are a couple of things to bear in mind:
If a value for a parameter is not specified, there will be no entry for it in the model file that is created. In this case, the default value stored internally in SPICE will be used. Put another way, if a value for a parameter is specified in a model file, then the model file value overrides that parameter's default value.
If the default entry for a parameter in the Wizard is '-' and a value for that parameter is not specifically entered, a default value of zero will be used (internal to SPICE) for calculations.
#### Semiconductor Capacitor
The following parameters are definable for this device model, using the Wizard. Entering a value will cause that parameter to be written to the generated MDL file.
| CJ |  | Junction bottom capacitance (in F/meters2). |
|---|---|---|
| CJSW |  | Junction sidewall capacitance (in F/meters). |
| DEFW |  | Default device width (in meters). (Default = 1e-6). |
| NARROW |  | Narrowing due to side etching (in meters). (Default = 0). |
#### Semiconductor Resistor
The following parameters are definable for this device model, using the Wizard. Entering a value will cause that parameter to be written to the generated MDL file.
| TC1 |  | First order temperature coefficient (in Ohms/˚C). (Default = 0) |
|---|---|---|
| TC2 |  | Second order temperature coefficient (in Ohms/˚C2). (Default = 0) |
| RSH |  | Sheet resistance (in Ohms). |
| DEFW |  | Default width (in meters). (Default = 1e-6). |
| NARROW |  | Narrowing due to side etching (in meters). (Default = 0). |
| TNOM |  | Parameter measurement temperature (in ˚C). If no value is specified, the default value assigned to TNOM on the Advanced tab of the Advanced Analyses Settings dialog will be used (Default = 27). |
#### Current-Controlled Switch
The following parameters are definable for this device model, using the Wizard. Entering a value will cause that parameter to be written to the generated MDL file.
| IT |  | Threshold current (in Amps). (Default = 0). |
|---|---|---|
| IH |  | Hysteresis current (in Amps). (Default = 0). |
| RON |  | ON resistance (in Ohms). (Default = 1). |
| ROFF |  | OFF resistance (in Ohms). By default, this is set to 1/GMIN. GMIN is an advanced SPICE parameter, specified on the Advanced tab of the Advanced Analyses Settings dialog. It sets the minimum conductance (maximum resistance) of any device in the circuit. Its default value is 1e-12 mhos, giving a default value for ROFF of 1000G Ohms. |
#### Voltage-Controlled Switch
The following parameters are definable for this device model, using the Wizard. Entering a value will cause that parameter to be written to the generated MDL file.
| VT |  | Threshold voltage (in Volts). (Default = 0). |
|---|---|---|
| VH |  | Hysteresis voltage (in Volts). (Default = 0). |
| RON |  | ON resistance (in Ohms). (Default = 1). |
| ROFF |  | OFF resistance (in Ohms). By default, this is set to 1/GMIN. GMIN is an advanced SPICE parameter, specified on the Advanced tab of the Advanced Analyses Settings dialog. It sets the minimum conductance (maximum resistance) of any device in the circuit. Its default value is 1e-12 mhos, giving a default value for ROFF of 1000G Ohms. |
#### Lossy Transmission Line
The following parameters are definable for this device model, using the Wizard. Entering a value (or setting a flag) will cause that parameter to be written to the generated MDL file.
| R |  | Resistance per unit length (in Ohms/unit). (Default = 0). |
|---|---|---|
| L |  | Inductance per unit length (in Henrys/unit). (Default = 0). |
| G |  | Conductance per unit length (in mhos/unit). (Default = 0). |
| C |  | Capacitance per unit length (in Farads/unit). (Default = 0). |
| LEN |  | Length of transmission line. |
| REL |  | Breakpoint control (in arbitrary units). (Default = 1). |
| ABS |  | Breakpoint control (in arbitrary units). (Default = 1). |
| NOSTEPLIMIT |  | A flag that, when set, will remove the restriction of limiting time-steps to less than the line delay. (Default = not set). |
| NOCONTROL |  | A flag that, when set, prevents limiting of the time-step, based on convolution error criteria. (Default = not set). |
| LININTERP |  | A flag that, when set, will use linear interpolation instead of the default quadratic interpolation, for calculation of delayed signals. (Default = not set). |
| MIXEDINTERP |  | A flag that, when set, uses a metric for determining whether quadratic interpolation is applicable and, if it isn't, uses linear interpolation. (Default = not set). |
| COMPACTREL |  | A specific quantity used to control the compaction of past history values used for convolution. By default, this quantity uses the value specified for the relative simulation error tolerance parameter ( RELTOL ), which is defined on the Advanced tab of the Advanced Analyses Settings dialog. |
| COMPACTABS |  | A specific quantity used to control the compaction of past history values used for convolution. By default, this quantity uses the value specified for the absolute current error tolerance parameter ( ABSTOL ), which is defined on the Advanced tab of the Advanced Analyses Settings dialog. |
| TRUNCNR |  | A flag that, when set, turns on the use of the Newton-Raphson iteration method to determine an appropriate time-step in the time-step control routines. (Default = not set, whereby a trial and error method is used – cutting the previous time-step in half each time). |
| TRUNCDONTCUT |  | A flag that, when set, removes the default cutting of the time-step to limit errors in the actual calculation of impulse-response related quantities. (Default = not set). |
For the resultant model to simulate, at least two of the R, L, G, C parameters must be given a value and also a value must be entered for the LEN parameter. You will not be able to proceed further in the Wizard until these conditions are met.
#### Uniform Distributed RC Transmission Line
The following parameters are definable for this device model, using the Wizard. Entering a value will cause that parameter to be written to the generated MDL file.
| K |  | Propagation constant. (Default = 2). |
|---|---|---|
| FMAX |  | Maximum frequency of interest (in Hertz). (Default = 1.0G). |
| RPERL |  | Redsistance per unit length (in Ohms/meter). (Default = 1000). |
| CPERL |  | Capacitance per unit length (in Farads/meter). (Default = 1.0e-15). |
| ISPERL |  | Saturation current per unit length (in Amps/meter). (Default = 0). |
| RSPERL |  | Diode resistance per unit length (in Ohms/meter). (Default = 0). |
### Device Models Created by Parameter Extraction from Data
For Diode and BJT devices, the Wizard extracts parameter information from the data you enter. The specific parameters extracted for inclusion in the model file will depend on the particular characteristics of the diode or BJT you have chosen to model.
The method of data entry varies between characteristics. In some cases, you will be required to enter direct data values, in others the entry of plot data. In any case, all data will be sourced from direct device measurements, a manufacturer's datasheet, or a combination of the two.
For plot-based data, entering more data points will provide the Wizard with a truer 'picture' of the source data, which in turn leads to the greater accuracy of extracted parameter values.
When you are required to enter plot data, enter a series of data points obtained from the graphical source data, into the grid provided by the Wizard. If you have the data stored in comma-separated value format ( `*.csv` ), you can import the data using the available **Import Data** button. The Wizard will take the data you enter and use it to extract the required model parameters. The results of the extraction are presented on a subsequent page of the Wizard – in terms of the extracted parameter values themselves, and a comparison plot of the data entered and values calculated using the extracted parameters. The image below illustrates an example of such a display of parameter results.
[![Enter source data for the Wizard to be able to extract the required model parameters.](../../../reference-pics/Dlg_SpiceModelWizard_ExtractData_AD23.webp?VersionId=oDRSV5ds38AHh4T0E9g7XHB.O_g97d2r)](../../../reference-pics/Dlg_SpiceModelWizard_ExtractData_AD23.webp?VersionId=oDRSV5ds38AHh4T0E9g7XHB.O_g97d2r)
Enter source data for the Wizard to be able to extract the required model parameters.
You can edit the extracted parameter values to further refine the accuracy of the diode model. The graphical comparison will be updated to reflect the changes.
#### Diode
The following sections detail each of the characteristics that you can choose to model for a diode device. Each section discusses the parameters extracted and the source data required by the Wizard to facilitate their extraction.
**Forward-bias current flow**
The following parameters are used to describe the DC current-voltage characteristics of the diode in the forward-bias region:
| IS |  | Saturation current (in Amps). |
|---|---|---|
| N |  | Emission coefficient. |
| RS |  | Ohmic resistance (in Ohms). |
To extract these parameters, a graph of the forward diode current (IF) versus the forward diode voltage (VF) is required. This graph can be obtained either from a manufacturer's datasheet or by measurements performed on a physical device.
The image below shows an example of such a graph, obtained from a datasheet, and also an example test circuit, from which direct measurements could be taken to obtain the required source data.
![Example graph and circuit for diode I-V characteristics in the forward-bias region.](../../../reference-pics/image026.webp?VersionId=fLOTmne4GLaJqQMpdI635gcfbpCzG4vd) ![](../../../reference-pics/image027.webp?VersionId=wJSONp3ClnTCAJBY9rWAW.qn2N2W49Ew)
Example graph and circuit for diode I-V characteristics in the forward-bias region.
Data is entered into the Wizard as a series of data points obtained from the source graph.
**Reverse-bias junction capacitance**
The following parameters are used to describe the capacitance of the diode when operating in the reverse-bias region:
| CJO |  | Zero-bias junction capacitance (in Farads). |
|---|---|---|
| M |  | Grading coefficient. |
| VJ |  | Junction potential (in Volts). |
To extract these parameters, a graph of the reverse-biased capacitance (Cd) versus the reverse diode voltage (VR) is required. This graph can be obtained either from a manufacturer's datasheet or by measurements performed on a physical device.
The image shows an example of such a graph, obtained from a datasheet, and also an example test circuit, from which direct measurements could be taken to obtain the required source data. The latter can be used if a capacitance meter is not available.
![Example graph and circuit for diode capacitance in the reverse-bias region.](../../../reference-pics/image029.webp?VersionId=_U9hGRwvXbUD6Fwk0SVk6PW3RXH_0La9) ![](../../../reference-pics/image030.webp?VersionId=GXvvrr571c8pZC2AS54yhtPZ12RhrrgB)
Example graph and circuit for diode capacitance in the reverse-bias region.
Data is entered into the Wizard as a series of data points obtained from the source graph.
The example circuit in the image above is based on the equation:
`I = C * (dv/dt)`
Solving this equation for C gives:
`C = I/(dv/dt)`
The circuit produces a voltage ramp from the source V1. By calculating the slope of this ramp voltage the `dv/dt` part of the equation can be obtained. By taking the measured diode current and dividing it by the slope of the ramp voltage, the diode capacitance curve can be obtained.
**Reverse-bias current flow**
The following parameters are used to describe the after-breakdown, reverse-bias current flow of the device:
| BV |  | Reverse breakdown voltage (in Volts). |
|---|---|---|
| IBV |  | Current at breakdown voltage (in Amps). |
To extract these parameters, the Wizard requires entry of the following two values:
Value for the reverse breakdown voltage.
Value for the current through the diode at the point of reverse breakdown.
These values can be obtained either from a manufacturer's datasheet or by measurements performed on a physical device. Datasheets will typically contain the electrical (DC) characteristics of a diode in tabular format, so it is just a question of locating these values and entering them exactly as they are reported.
If the source data is graphical – typical of measurements taken directly from a physical device – you will need to 'read-off' these two values at the point where the diode begins to break down. The image below shows an example of such a graph.
![Graphically obtaining the current and voltage values at the reverse-breakdown point.](../../../reference-pics/image032.webp?VersionId=C.78i9.5JLIFimIlVwWzQQOJxPeFzXj2)
Graphically obtaining the current and voltage values at the reverse-breakdown point.
Although the values may be negative with respect to their display on the graph, when entered into the respective fields in the Wizard, they should be entered as positive values only.
**Reverse recovery characteristics**
The following parameter is used to model the reverse-recovery time of the diode while switching the diode from forward to reverse bias:
| TT |  | Transit time (in seconds). |
|---|---|---|
Direct measurement of this data is possible, but requires specialized equipment as the transit time of a diode can be as small as 1E-9s.
To extract this parameter, the Wizard requires entry of the reverse-recovery time of the diode ( `T rr` ), at the point where the forward current is equal to the reverse current (i.e. `IR/IF=1` ). This data is typically found in the manufacturer datasheets for switching diodes in the form of simple numerical data.
The image below illustrates the appearance of this information in a manufacturer's datasheet. The value of interest in the image – the entry to be made into the Wizard – is 4ns.
![Obtaining the reverse-recovery time for a diode.](../../../reference-pics/image035.webp?VersionId=tMajtvs9QU1ojqayx6o51GrMy7tcTw9u)
Obtaining the reverse-recovery time for a diode.
#### Bipolar Junction Transistor (BJT)
When creating a Bipolar Junction Transistor (BJT) model, the SPICE Model Wizard requires you to choose the source data from which the parameter information will be extracted:
Measured Data – select this option if your source data comes from physical device measurements and you wish to develop an accurate model that describes all aspects of DC behavior.
Manufacturer Datasheet – select this option if your source data comes from a datasheet. Datasheets generally do not contain the level of information required to model all aspects of the BJT device. However, they will typically contain enough information to create a device model for use in the forward active region only.
When creating a BJT model, the Wizard also requires that you specify the transistor's polarity - NPN or PNP.
The differences between these two options mainly affect how the parameters modeling the DC current-voltage characteristics of the BJT are extracted. With respect to reverse-bias junction capacitances and transit times, the way in which the parameters are extracted are identical between the two.
The following sections detail each of the characteristics that you can choose to model for a BJT device, and in relation to the type of source data (measured data or datasheet). The parameters extracted in each case and the source data required by the Wizard to facilitate their extraction is discussed.
**Characteristics Modeled using Measured Data**
The following characteristics can be modelled when using data acquired from direct measurements made on the physical device.
**Forward-Bias Parameters** The following parameters are used to describe the DC current-voltage characteristics of the BJT in the forward-bias region: IS Transport saturation current (in Amps). BF Ideal maximum forward beta. NF Forward current emission coefficient. RB Zero-bias base resistance (in Ohms). RC Collector resistance (in Ohms). RE Emitter resistance (in Ohms). IKF Corner for forward beta high current roll-off (in Amps). ISE B-E leakage saturation current (in Amps). NE B-E leakage emission coefficient. VAF Forward Early voltage (in Volts). The following sections detail the measurement data required, entry from which will enable the Wizard to extract these parameters.
 
 
*
*
B
a
s
e
-
E
m
i
t
t
e
r
 
V
o
l
t
a
g
e
 
v
e
r
s
u
s
 
B
a
s
e
 
C
u
r
r
e
n
t
*
*
 
T
h
i
s
 
d
a
t
a
 
i
s
 
u
s
e
d
 
f
o
r
 
i
n
i
t
i
a
l
 
e
x
t
r
a
c
t
i
o
n
 
o
f
 
t
h
e
 
R
C
 
p
a
r
a
m
e
t
e
r
.
 
T
h
e
 
i
m
a
g
e
 
b
e
l
o
w
 
s
h
o
w
s
 
a
n
 
e
x
a
m
p
l
e
 
g
r
a
p
h
 
o
f
 
t
h
e
 
B
a
s
e
-
E
m
i
t
t
e
r
 
v
o
l
t
a
g
e
 
(
V
B
E
)
 
v
e
r
s
u
s
 
B
a
s
e
 
c
u
r
r
e
n
t
 
(
I
B
)
,
 
a
n
d
 
a
l
s
o
 
a
n
 
e
x
a
m
p
l
e
 
t
e
s
t
 
c
i
r
c
u
i
t
,
 
f
r
o
m
 
w
h
i
c
h
 
m
e
a
s
u
r
e
m
e
n
t
s
 
c
o
u
l
d
 
b
e
 
t
a
k
e
n
 
t
o
 
o
b
t
a
i
n
 
t
h
e
 
d
a
t
a
.
 
T
h
e
 
c
i
r
c
u
i
t
 
f
o
r
c
e
s
 
a
 
c
u
r
r
e
n
t
 
i
n
t
o
 
t
h
e
 
B
a
s
e
,
 
w
h
i
l
e
 
m
e
a
s
u
r
i
n
g
 
t
h
e
 
o
p
e
n
-
c
i
r
c
u
i
t
 
b
a
s
e
-
e
m
i
t
t
e
r
 
v
o
l
t
a
g
e
.
 
[
!
[
E
x
a
m
p
l
e
 
g
r
a
p
h
 
a
n
d
 
c
i
r
c
u
i
t
 
f
o
r
 
V
B
E
 
v
s
.
 
I
B
.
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
4
9
8
/
i
m
a
g
e
0
3
8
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
V
r
x
J
M
K
l
u
8
r
e
h
1
h
h
n
3
F
u
m
H
Q
n
L
X
M
P
d
Z
R
x
o
)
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
4
9
8
/
i
m
a
g
e
0
3
8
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
V
r
x
J
M
K
l
u
8
r
e
h
1
h
h
n
3
F
u
m
H
Q
n
L
X
M
P
d
Z
R
x
o
)

E
x
a
m
p
l
e
 
g
r
a
p
h
 
a
n
d
 
c
i
r
c
u
i
t
 
f
o
r
 
V
B
E
 
v
s
.
 
I
B
.
 
D
a
t
a
 
i
s
 
e
n
t
e
r
e
d
 
i
n
t
o
 
t
h
e
 
W
i
z
a
r
d
 
a
s
 
a
 
s
e
r
i
e
s
 
o
f
 
d
a
t
a
 
p
o
i
n
t
s
 
o
b
t
a
i
n
e
d
 
f
r
o
m
 
t
h
e
 
s
o
u
r
c
e
 
g
r
a
p
h
.
 
 
*
*
C
o
l
l
e
c
t
o
r
-
E
m
i
t
t
e
r
 
V
o
l
t
a
g
e
 
v
e
r
s
u
s
 
B
a
s
e
 
C
u
r
r
e
n
t
*
*
 
T
h
i
s
 
d
a
t
a
 
i
s
 
u
s
e
d
 
f
o
r
 
i
n
i
t
i
a
l
 
e
x
t
r
a
c
t
i
o
n
 
o
f
 
t
h
e
 
R
E
 
p
a
r
a
m
e
t
e
r
.
 
T
h
e
 
i
m
a
g
e
 
b
e
l
o
w
 
s
h
o
w
s
 
a
n
 
e
x
a
m
p
l
e
 
g
r
a
p
h
 
o
f
 
t
h
e
 
C
o
l
l
e
c
t
o
r
-
E
m
i
t
t
e
r
 
v
o
l
t
a
g
e
 
(
V
C
E
)
 
v
e
r
s
u
s
 
B
a
s
e
 
c
u
r
r
e
n
t
 
(
I
B
)
,
 
a
n
d
 
a
l
s
o
 
a
n
 
e
x
a
m
p
l
e
 
t
e
s
t
 
c
i
r
c
u
i
t
,
 
f
r
o
m
 
w
h
i
c
h
 
m
e
a
s
u
r
e
m
e
n
t
s
 
c
o
u
l
d
 
b
e
 
t
a
k
e
n
 
t
o
 
o
b
t
a
i
n
 
t
h
e
 
d
a
t
a
.
 
T
h
e
 
c
i
r
c
u
i
t
 
f
o
r
c
e
s
 
a
 
c
u
r
r
e
n
t
 
i
n
t
o
 
t
h
e
 
B
a
s
e
,
 
w
h
i
l
e
 
m
e
a
s
u
r
i
n
g
 
t
h
e
 
o
p
e
n
-
c
i
r
c
u
i
t
 
C
o
l
l
e
c
t
o
r
-
E
m
i
t
t
e
r
 
v
o
l
t
a
g
e
.
 
[
!
[
E
x
a
m
p
l
e
 
g
r
a
p
h
 
a
n
d
 
c
i
r
c
u
i
t
 
f
o
r
 
V
C
E
 
v
s
.
 
I
B
.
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
4
9
8
/
i
m
a
g
e
0
4
0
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
B
E
t
g
u
E
S
V
J
D
A
E
r
N
F
O
j
8
Q
b
v
n
S
B
r
Q
Y
s
A
N
r
y
)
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
4
9
8
/
i
m
a
g
e
0
4
0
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
B
E
t
g
u
E
S
V
J
D
A
E
r
N
F
O
j
8
Q
b
v
n
S
B
r
Q
Y
s
A
N
r
y
)

E
x
a
m
p
l
e
 
g
r
a
p
h
 
a
n
d
 
c
i
r
c
u
i
t
 
f
o
r
 
V
C
E
 
v
s
.
 
I
B
.
 
D
a
t
a
 
i
s
 
e
n
t
e
r
e
d
 
i
n
t
o
 
t
h
e
 
W
i
z
a
r
d
 
a
s
 
a
 
s
e
r
i
e
s
 
o
f
 
d
a
t
a
 
p
o
i
n
t
s
 
o
b
t
a
i
n
e
d
 
f
r
o
m
 
t
h
e
 
s
o
u
r
c
e
 
g
r
a
p
h
.
 
 
*
*
F
o
r
w
a
r
d
 
G
u
m
m
e
l
 
P
l
o
t
*
*
 
T
h
i
s
 
d
a
t
a
 
i
s
 
p
r
i
m
a
r
i
l
y
 
u
s
e
d
 
t
o
 
e
x
t
r
a
c
t
 
t
h
e
 
I
S
,
 
B
F
,
 
N
F
,
 
R
B
,
 
I
K
F
,
 
I
S
E
 
a
n
d
 
N
E
 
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
.
 
I
t
 
i
s
 
a
l
s
o
 
u
s
e
d
 
t
o
 
o
p
t
i
m
i
z
e
 
t
h
e
 
R
C
,
 
R
E
 
a
n
d
 
V
A
F
 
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
.
 
T
h
e
 
i
m
a
g
e
 
b
e
l
o
w
 
s
h
o
w
s
 
a
n
 
e
x
a
m
p
l
e
 
G
u
m
m
e
l
 
p
l
o
t
,
 
a
n
d
 
a
l
s
o
 
a
n
 
e
x
a
m
p
l
e
 
t
e
s
t
 
c
i
r
c
u
i
t
,
 
f
r
o
m
 
w
h
i
c
h
 
m
e
a
s
u
r
e
m
e
n
t
s
 
c
o
u
l
d
 
b
e
 
t
a
k
e
n
 
t
o
 
o
b
t
a
i
n
 
t
h
e
 
d
a
t
a
.
 
T
h
e
 
G
u
m
m
e
l
 
p
l
o
t
 
i
l
l
u
s
t
r
a
t
e
s
:
 
T
h
e
 
B
a
s
e
-
C
o
l
l
e
c
t
o
r
 
v
o
l
t
a
g
e
 
(
V
B
C
)
 
i
s
 
h
e
l
d
 
a
t
 
z
e
r
o
 
v
o
l
t
s
.
 
[
!
[
E
x
a
m
p
l
e
 
f
o
r
w
a
r
d
 
G
u
m
m
e
l
 
p
l
o
t
 
a
n
d
 
t
e
s
t
 
c
i
r
c
u
i
t
.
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
4
9
8
/
i
m
a
g
e
0
4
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
g
O
e
f
0
T
j
W
m
Z
S
O
f
G
E
a
o
o
4
o
6
c
P
3
g
a
b
t
K
9
h
k
)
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
4
9
8
/
i
m
a
g
e
0
4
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
g
O
e
f
0
T
j
W
m
Z
S
O
f
G
E
a
o
o
4
o
6
c
P
3
g
a
b
t
K
9
h
k
)

E
x
a
m
p
l
e
 
f
o
r
w
a
r
d
 
G
u
m
m
e
l
 
p
l
o
t
 
a
n
d
 
t
e
s
t
 
c
i
r
c
u
i
t
.
 
D
a
t
a
 
i
s
 
e
n
t
e
r
e
d
 
i
n
t
o
 
t
h
e
 
W
i
z
a
r
d
 
a
s
 
a
 
s
e
r
i
e
s
 
o
f
 
d
a
t
a
 
p
o
i
n
t
s
 
o
b
t
a
i
n
e
d
 
f
r
o
m
 
t
h
e
 
s
o
u
r
c
e
 
G
u
m
m
e
l
 
p
l
o
t
.
 
T
h
e
 
r
a
w
 
I
B
 
a
n
d
 
I
C
 
v
a
l
u
e
s
 
m
u
s
t
 
b
e
 
e
n
t
e
r
e
d
 
–
 
t
h
e
 
W
i
z
a
r
d
 
w
i
l
l
 
a
p
p
l
y
 
t
h
e
 
L
N
 
f
u
n
c
t
i
o
n
 
t
o
 
t
h
e
 
c
u
r
v
e
 
d
a
t
a
.
 
 
 
 
B
a
s
e
 
c
u
r
r
e
n
t
 
v
e
r
s
u
s
 
B
a
s
e
-
E
m
i
t
t
e
r
 
v
o
l
t
a
g
e
 
(
I
B
 
v
s
.
 
V
B
E
)
.
 
 
 
 
C
o
l
l
e
c
t
o
r
 
c
u
r
r
e
n
t
 
v
e
r
s
u
s
 
B
a
s
e
-
E
m
i
t
t
e
r
 
v
o
l
t
a
g
e
 
(
I
C
 
v
s
.
 
V
B
E
)
.
 
 
*
*
C
o
l
l
e
c
t
o
r
 
C
u
r
r
e
n
t
 
v
e
r
s
u
s
 
B
a
s
e
-
E
m
i
t
t
e
r
 
V
o
l
t
a
g
e
*
*
 
T
h
i
s
 
d
a
t
a
 
i
s
 
u
s
e
d
 
f
o
r
 
i
n
i
t
i
a
l
 
e
x
t
r
a
c
t
i
o
n
 
o
f
 
t
h
e
 
V
A
F
 
p
a
r
a
m
e
t
e
r
.
 
T
h
e
 
i
m
a
g
e
 
b
e
l
o
w
 
s
h
o
w
s
 
a
n
 
e
x
a
m
p
l
e
 
g
r
a
p
h
 
o
f
 
t
h
e
 
C
o
l
l
e
c
t
o
r
 
C
u
r
r
e
n
t
 
(
I
C
)
 
v
e
r
s
u
s
 
B
a
s
e
-
E
m
i
t
t
e
r
 
v
o
l
t
a
g
e
 
(
V
B
E
)
,
 
a
n
d
 
a
l
s
o
 
a
n
 
e
x
a
m
p
l
e
 
t
e
s
t
 
c
i
r
c
u
i
t
,
 
f
r
o
m
 
w
h
i
c
h
 
m
e
a
s
u
r
e
m
e
n
t
s
 
c
o
u
l
d
 
b
e
 
t
a
k
e
n
 
t
o
 
o
b
t
a
i
n
 
t
h
e
 
d
a
t
a
.
 
T
h
e
 
c
i
r
c
u
i
t
 
i
s
 
u
s
e
d
 
t
o
 
g
e
n
e
r
a
t
e
 
t
w
o
 
c
u
r
v
e
s
 
o
f
 
I
C
 
v
s
.
 
V
B
E
,
 
f
o
r
 
t
w
o
 
d
i
f
f
e
r
e
n
t
 
v
a
l
u
e
s
 
o
f
 
B
a
s
e
-
C
o
l
l
e
c
t
o
r
 
v
o
l
t
a
g
e
 
(
V
B
C
)
.
 
T
h
e
 
c
u
r
v
e
s
 
s
h
o
u
l
d
 
b
e
 
m
e
a
s
u
r
e
d
 
a
t
 
c
u
r
r
e
n
t
s
 
a
s
 
l
o
w
 
a
s
 
p
o
s
s
i
b
l
e
 
a
n
d
 
w
i
t
h
 
V
B
C
 
a
s
 
c
l
o
s
e
 
t
o
 
z
e
r
o
 
v
o
l
t
s
 
a
s
 
p
r
a
c
t
i
c
a
l
.
 
[
!
[
E
x
a
m
p
l
e
 
g
r
a
p
h
s
 
a
n
d
 
c
i
r
c
u
i
t
 
f
o
r
 
V
B
E
 
v
s
.
 
I
C
.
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
4
9
8
/
i
m
a
g
e
0
4
4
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
J
N
L
0
L
z
M
c
s
V
7
v
B
a
Z
d
S
b
4
_
Q
l
3
E
k
9
c
l
K
c
c
q
)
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
4
9
8
/
i
m
a
g
e
0
4
4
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
J
N
L
0
L
z
M
c
s
V
7
v
B
a
Z
d
S
b
4
_
Q
l
3
E
k
9
c
l
K
c
c
q
)

E
x
a
m
p
l
e
 
g
r
a
p
h
s
 
a
n
d
 
c
i
r
c
u
i
t
 
f
o
r
 
V
B
E
 
v
s
.
 
I
C
.
 
D
a
t
a
 
i
s
 
e
n
t
e
r
e
d
 
i
n
t
o
 
t
h
e
 
W
i
z
a
r
d
 
a
s
 
a
 
s
e
r
i
e
s
 
o
f
 
d
a
t
a
 
p
o
i
n
t
s
 
i
n
t
o
 
t
w
o
 
t
a
b
l
e
s
 
–
 
o
n
e
 
f
o
r
 
e
a
c
h
 
s
o
u
r
c
e
 
d
a
t
a
 
c
u
r
v
e
.
 
T
h
e
 
v
a
l
u
e
 
u
s
e
d
 
f
o
r
 
V
B
C
 
a
l
s
o
 
h
a
s
 
t
o
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
a
c
h
 
c
a
s
e
.
**Reverse-Bias Parameters** The following parameters are used to describe the DC current-voltage characteristics of the BJT in the reverse-bias region: IS Transport saturation current (in Amps). BR Ideal maximum reverse beta. NR Reverse current emission coefficient. RB Zero-bias base resistance (in Ohms). RC Collector resistance (in Ohms). RE Emitter resistance (in Ohms). IKR Corner for reverse beta high current roll-off (in Amps). ISC B-C leakage saturation current (in Amps). NC B-C leakage emission coefficient. VAR Reverse Early voltage (in Volts). The following sections detail the measurement data required, entry from which will enable the Wizard to extract these parameters. For information on the data required to extract the initial value for the RC parameter, see the previous section Base-Emitter Voltage versus Base Current . For information on the data required to extract the initial value for the RE parameter, see the previous section Collector-Emitter Voltage versus Base Current .
 
 
*
*
R
e
v
e
r
s
e
 
G
u
m
m
e
l
 
P
l
o
t
*
*
 
T
h
i
s
 
d
a
t
a
 
i
s
 
p
r
i
m
a
r
i
l
y
 
u
s
e
d
 
t
o
 
e
x
t
r
a
c
t
 
t
h
e
 
I
S
,
 
B
R
,
 
N
R
,
 
R
B
,
 
I
K
R
,
 
I
S
C
 
a
n
d
 
N
C
 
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
.
 
I
t
 
i
s
 
a
l
s
o
 
u
s
e
d
 
t
o
 
o
p
t
i
m
i
z
e
 
t
h
e
 
R
C
,
 
R
E
 
a
n
d
 
V
A
R
 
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
.
 
T
h
e
 
i
m
a
g
e
 
b
e
l
o
w
 
s
h
o
w
s
 
a
n
 
e
x
a
m
p
l
e
 
G
u
m
m
e
l
 
p
l
o
t
,
 
a
n
d
 
a
l
s
o
 
a
n
 
e
x
a
m
p
l
e
 
t
e
s
t
 
c
i
r
c
u
i
t
,
 
f
r
o
m
 
w
h
i
c
h
 
m
e
a
s
u
r
e
m
e
n
t
s
 
c
o
u
l
d
 
b
e
 
t
a
k
e
n
 
t
o
 
o
b
t
a
i
n
 
t
h
e
 
d
a
t
a
.
 
T
h
e
 
G
u
m
m
e
l
 
p
l
o
t
 
i
l
l
u
s
t
r
a
t
e
s
:
 
T
h
e
 
B
a
s
e
-
E
m
i
t
t
e
r
 
v
o
l
t
a
g
e
 
(
V
B
E
)
 
i
s
 
h
e
l
d
 
a
t
 
z
e
r
o
 
v
o
l
t
s
.
 
[
!
[
E
x
a
m
p
l
e
 
r
e
v
e
r
s
e
 
G
u
m
m
e
l
 
p
l
o
t
 
a
n
d
 
t
e
s
t
 
c
i
r
c
u
i
t
.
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
4
9
8
/
i
m
a
g
e
0
4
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
I
U
p
i
U
F
4
p
D
x
8
S
G
5
A
v
Q
r
5
c
4
a
8
B
L
V
h
1
O
3
o
z
)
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
4
9
8
/
i
m
a
g
e
0
4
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
I
U
p
i
U
F
4
p
D
x
8
S
G
5
A
v
Q
r
5
c
4
a
8
B
L
V
h
1
O
3
o
z
)

E
x
a
m
p
l
e
 
r
e
v
e
r
s
e
 
G
u
m
m
e
l
 
p
l
o
t
 
a
n
d
 
t
e
s
t
 
c
i
r
c
u
i
t
.
 
D
a
t
a
 
i
s
 
e
n
t
e
r
e
d
 
i
n
t
o
 
t
h
e
 
W
i
z
a
r
d
 
a
s
 
a
 
s
e
r
i
e
s
 
o
f
 
d
a
t
a
 
p
o
i
n
t
s
 
o
b
t
a
i
n
e
d
 
f
r
o
m
 
t
h
e
 
s
o
u
r
c
e
 
G
u
m
m
e
l
 
p
l
o
t
.
 
T
h
e
 
r
a
w
 
I
B
 
a
n
d
 
I
E
 
v
a
l
u
e
s
 
m
u
s
t
 
b
e
 
e
n
t
e
r
e
d
 
-
 
t
h
e
 
W
i
z
a
r
d
 
w
i
l
l
 
a
p
p
l
y
 
t
h
e
 
L
N
 
f
u
n
c
t
i
o
n
 
t
o
 
t
h
e
 
c
u
r
v
e
 
d
a
t
a
.
 
 
 
 
B
a
s
e
 
c
u
r
r
e
n
t
 
v
e
r
s
u
s
 
B
a
s
e
-
C
o
l
l
e
c
t
o
r
 
v
o
l
t
a
g
e
 
(
I
B
 
v
s
.
 
V
B
C
)
.
 
 
 
 
E
m
i
t
t
e
r
 
C
u
r
r
e
n
t
 
v
e
r
s
u
s
 
B
a
s
e
-
C
o
l
l
e
c
t
o
r
 
v
o
l
t
a
g
e
 
(
I
E
 
v
s
.
 
V
B
C
)
.
 
 
*
*
E
m
i
t
t
e
r
 
C
u
r
r
e
n
t
 
v
e
r
s
u
s
 
B
a
s
e
-
C
o
l
l
e
c
t
o
r
 
V
o
l
t
a
g
e
*
*
 
T
h
i
s
 
d
a
t
a
 
i
s
 
u
s
e
d
 
f
o
r
 
i
n
i
t
i
a
l
 
e
x
t
r
a
c
t
i
o
n
 
o
f
 
t
h
e
 
V
A
R
 
p
a
r
a
m
e
t
e
r
.
 
T
h
e
 
i
m
a
g
e
 
b
e
l
o
w
 
s
h
o
w
s
 
a
n
 
e
x
a
m
p
l
e
 
g
r
a
p
h
 
o
f
 
t
h
e
 
E
m
i
t
t
e
r
 
C
u
r
r
e
n
t
 
(
I
E
)
 
v
e
r
s
u
s
 
B
a
s
e
-
C
o
l
l
e
c
t
o
r
 
v
o
l
t
a
g
e
 
(
V
B
C
)
,
 
a
n
d
 
a
l
s
o
 
a
n
 
e
x
a
m
p
l
e
 
t
e
s
t
 
c
i
r
c
u
i
t
,
 
f
r
o
m
 
w
h
i
c
h
 
m
e
a
s
u
r
e
m
e
n
t
s
 
c
o
u
l
d
 
b
e
 
t
a
k
e
n
 
t
o
 
o
b
t
a
i
n
 
t
h
e
 
d
a
t
a
.
 
T
h
e
 
c
i
r
c
u
i
t
 
i
s
 
u
s
e
d
 
t
o
 
g
e
n
e
r
a
t
e
 
t
w
o
 
c
u
r
v
e
s
 
o
f
 
I
E
 
v
s
.
 
V
B
C
,
 
f
o
r
 
t
w
o
 
d
i
f
f
e
r
e
n
t
 
v
a
l
u
e
s
 
o
f
 
B
a
s
e
-
E
m
i
t
t
e
r
 
v
o
l
t
a
g
e
 
(
V
B
E
)
.
 
T
h
e
 
c
u
r
v
e
s
 
s
h
o
u
l
d
 
b
e
 
m
e
a
s
u
r
e
d
 
a
t
 
c
u
r
r
e
n
t
s
 
a
s
 
l
o
w
 
a
s
 
p
o
s
s
i
b
l
e
 
a
n
d
 
w
i
t
h
 
V
B
E
 
a
s
 
c
l
o
s
e
 
t
o
 
z
e
r
o
 
v
o
l
t
s
 
a
s
 
p
r
a
c
t
i
c
a
l
.
 
[
!
[
E
x
a
m
p
l
e
 
g
r
a
p
h
s
 
a
n
d
 
c
i
r
c
u
i
t
 
f
o
r
 
I
E
 
v
s
.
 
V
B
C
.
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
4
9
8
/
i
m
a
g
e
0
4
8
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
9
k
9
T
x
k
a
T
i
T
y
6
j
8
h
2
t
a
V
E
t
2
D
6
4
w
.
2
D
.
m
q
)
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
4
9
8
/
i
m
a
g
e
0
4
8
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
9
k
9
T
x
k
a
T
i
T
y
6
j
8
h
2
t
a
V
E
t
2
D
6
4
w
.
2
D
.
m
q
)

E
x
a
m
p
l
e
 
g
r
a
p
h
s
 
a
n
d
 
c
i
r
c
u
i
t
 
f
o
r
 
I
E
 
v
s
.
 
V
B
C
.
 
D
a
t
a
 
i
s
 
e
n
t
e
r
e
d
 
i
n
t
o
 
t
h
e
 
W
i
z
a
r
d
 
a
s
 
a
 
s
e
r
i
e
s
 
o
f
 
d
a
t
a
 
p
o
i
n
t
s
 
i
n
t
o
 
t
w
o
 
t
a
b
l
e
s
 
–
 
o
n
e
 
f
o
r
 
e
a
c
h
 
s
o
u
r
c
e
 
d
a
t
a
 
c
u
r
v
e
.
 
T
h
e
 
v
a
l
u
e
 
u
s
e
d
 
f
o
r
 
V
B
E
 
a
l
s
o
 
h
a
s
 
t
o
 
b
e
 
e
n
t
e
r
e
d
 
i
n
 
e
a
c
h
 
c
a
s
e
.
**Characteristics Modeled using Data from a Manufacturer's Datasheet**
The following characteristics can be modeled when using data acquired from a manufacturer's datasheet.
**Forward-Bias Parameters** The following parameters are used to describe the DC current-voltage characteristics of the BJT in the forward-bias region: IS Transport saturation current (in Amps). BF Ideal maximum forward beta. NF Forward current emission coefficient. RE Emitter resistance (in Ohms). IKF Corner for forward beta high current roll-off (in Amps). ISE B-E leakage saturation current (in Amps). NE B-E leakage emission coefficient. The following sections detail the data required, entry from which will enable the Wizard to extract these parameters.
 
 
*
*
B
a
s
e
-
E
m
i
t
t
e
r
 
V
o
l
t
a
g
e
 
v
e
r
s
u
s
 
C
o
l
l
e
c
t
o
r
 
C
u
r
r
e
n
t
*
*
 
D
a
t
a
s
h
e
e
t
s
 
t
y
p
i
c
a
l
l
y
 
h
a
v
e
 
t
h
e
s
e
 
c
u
r
v
e
s
 
i
n
 
a
 
'
f
o
r
c
e
d
 
b
e
t
a
'
 
o
r
 
'
s
a
t
u
r
a
t
e
d
'
 
c
o
n
d
i
t
i
o
n
.
 
T
h
i
s
 
d
a
t
a
 
i
s
 
u
s
e
d
 
t
o
 
e
x
t
r
a
c
t
 
t
h
e
 
I
S
,
 
N
F
,
 
R
E
 
a
n
d
 
I
K
F
 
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
.
 
T
h
e
 
i
m
a
g
e
 
b
e
l
o
w
 
s
h
o
w
s
 
a
n
 
e
x
a
m
p
l
e
 
g
r
a
p
h
 
o
f
 
t
h
e
 
B
a
s
e
-
E
m
i
t
t
e
r
 
v
o
l
t
a
g
e
 
(
V
B
E
)
 
v
e
r
s
u
s
 
t
h
e
 
C
o
l
l
e
c
t
o
r
 
c
u
r
r
e
n
t
 
(
I
C
)
,
 
o
b
t
a
i
n
e
d
 
f
r
o
m
 
a
 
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
4
9
8
/
i
m
a
g
e
0
5
1
.
g
i
f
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
h
A
b
8
G
p
g
L
2
k
f
3
B
3
k
k
W
i
z
4
0
J
W
b
s
5
3
b
N
L
2
p
)
 
D
a
t
a
 
i
s
 
e
n
t
e
r
e
d
 
i
n
t
o
 
t
h
e
 
W
i
z
a
r
d
 
a
s
 
a
 
s
e
r
i
e
s
 
o
f
 
d
a
t
a
 
p
o
i
n
t
s
 
o
b
t
a
i
n
e
d
 
f
r
o
m
 
t
h
e
 
s
o
u
r
c
e
 
g
r
a
p
h
.
 
T
h
e
 
r
a
w
 
I
C
 
v
a
l
u
e
s
 
m
u
s
t
 
b
e
 
e
n
t
e
r
e
d
 
-
 
t
h
e
 
W
i
z
a
r
d
 
w
i
l
l
 
a
p
p
l
y
 
t
h
e
 
L
N
 
f
u
n
c
t
i
o
n
 
t
o
 
t
h
e
 
c
u
r
v
e
 
d
a
t
a
.
 
T
h
e
 
v
a
l
u
e
 
f
o
r
 
t
h
e
 
f
o
r
c
e
d
 
b
e
t
a
 
r
a
t
i
o
 
o
f
 
t
h
e
 
c
u
r
v
e
 
(
β
 
=
 
I
C
/
I
B
)
 
a
l
s
o
 
n
e
e
d
s
 
t
o
 
b
e
 
e
n
t
e
r
e
d
.
 
I
n
 
t
h
e
 
e
x
a
m
p
l
e
 
p
l
o
t
 
o
f
 
t
h
e
 
i
m
a
g
e
 
a
b
o
v
e
,
 
t
h
i
s
 
v
a
l
u
e
 
i
s
 
s
h
o
w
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
l
e
f
t
 
o
f
 
t
h
e
 
g
r
a
p
h
,
 
a
n
d
 
s
o
 
t
h
e
 
v
a
l
u
e
 
1
0
 
w
o
u
l
d
 
b
e
 
e
n
t
e
r
e
d
.
 
 
*
*
D
C
 
C
u
r
r
e
n
t
 
G
a
i
n
 
v
e
r
s
u
s
 
C
o
l
l
e
c
t
o
r
 
C
u
r
r
e
n
t
*
*
 
T
h
i
s
 
d
a
t
a
 
i
s
 
u
s
e
d
 
t
o
 
e
x
t
r
a
c
t
 
t
h
e
 
B
F
,
 
N
E
,
 
I
S
E
 
a
n
d
 
I
K
F
 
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
.
 
T
h
e
 
i
m
a
g
e
 
b
e
l
o
w
 
s
h
o
w
s
 
a
n
 
e
x
a
m
p
l
e
 
g
r
a
p
h
 
o
f
 
t
h
e
 
D
C
 
c
u
r
r
e
n
t
 
g
a
i
n
 
(
h
F
E
)
 
v
e
r
s
u
s
 
t
h
e
 
C
o
l
l
e
c
t
o
r
 
c
u
r
r
e
n
t
 
(
I
C
)
,
 
o
b
t
a
i
n
e
d
 
f
r
o
m
 
a
 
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

D
a
t
a
 
i
s
 
e
n
t
e
r
e
d
 
i
n
t
o
 
t
h
e
 
W
i
z
a
r
d
 
a
s
 
a
 
s
e
r
i
e
s
 
o
f
 
d
a
t
a
 
p
o
i
n
t
s
 
o
b
t
a
i
n
e
d
 
f
r
o
m
 
t
h
e
 
s
o
u
r
c
e
 
g
r
a
p
h
.
 
F
o
r
 
a
c
c
u
r
a
c
y
,
 
v
a
l
u
e
s
 
f
o
r
 
t
h
e
 
D
C
 
c
u
r
r
e
n
t
 
g
a
i
n
 
s
h
o
u
l
d
 
b
e
 
e
n
t
e
r
e
d
 
f
o
r
 
l
o
w
,
 
m
e
d
i
u
m
 
a
n
d
 
h
i
g
h
 
v
a
l
u
e
s
 
o
f
 
C
o
l
l
e
c
t
o
r
 
c
u
r
r
e
n
t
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
4
4
9
8
/
i
m
a
g
e
0
5
3
.
g
i
f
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
r
c
B
S
I
Q
S
L
w
G
J
_
k
l
.
0
5
V
o
4
c
H
v
f
E
T
Y
P
J
D
U
g
)
**Forward Early Voltage** The following parameter is used to model the effect of base-width modulation in the Gummel-Poon transistor model: VAF Forward Early voltage (in Volts). To extract this parameter you will need to enter a point from the Output Admittance (hOE) versus Collector current (IC) curve. The image below shows an example of such a curve. ![](../../../reference-pics/image055.gif?VersionId=UN8d0Z0wTdb7N5_MwHod1TbOdJnWHAAm) Read off any value on the curve. In the example of the image above, we can read off IC = 1mA and hOE = 30μmhos. Typically, the data appears in tabular format, an example of which is shown in the image below. ![Example tabular entry for Output Admittance.](../../../reference-pics/image057.webp?VersionId=v1ho57ZHdfpGhzz_a9LdR53pDRqGyWiA)
Example tabular entry for Output Admittance. The values of interest in the image – and the entries to be made in the Wizard – are 1mA for the Collector current and 30μmhos for the Output Admittance (the maximum value is typically used).
**Characteristics Modeled using Measured or Manufacturer Data**
Reverse-bias junction capacitance data is typically obtained from direct device measurements.
The following characteristics can be modeled when using data acquired from either a manufacturer's datasheet or from direct measurements made on a physical device.
Base-Emitter Capacitance The following parameters are used to describe the reverse-bias junction capacitance of the Base-Emitter junction: CJE B-E zero-bias depletion capacitance (in Farads). MJE B-E junction exponential factor. VJE B-E built-in potential (in Volts). To extract these parameters, a graph of the reverse-biased B-E junction capacitance (Cj) versus the voltage characteristics (VBE) is required. If a capacitance meter is not available, the example test circuit of the image below could be used to obtain the data. The image also shows example graphs obtained from such a circuit – plotting VBE and Cj against time respectively. From these graphs, the values for VBE and Cj at corresponding points in time can be easily read-off. [![Example circuit and graphs for reverse-bias B-E junction capacitance.](../../../reference-pics/image060.webp?VersionId=EErX0TlGAFyL65nzo2C94IU9pmBipkbt)](../../../reference-pics/image060.webp?VersionId=EErX0TlGAFyL65nzo2C94IU9pmBipkbt)
Example circuit and graphs for reverse-bias B-E junction capacitance. Data is entered into the Wizard as a series of data points obtained from the source graph(s). The example circuit in the image above is based on the equation: `I = C * (dv/dt)` Solving this equation for C gives: `C = I/(dv/dt)` The circuit produces a voltage ramp from the source V1. By calculating the slope of this ramp voltage the `dv/dt` part of the equation can be obtained. By taking the measured diode current and dividing it by the slope of the ramp voltage, the diode capacitance curve can be obtained. The two graphs in the image above relate to the circuit as follows:
 
 
T
o
p
 
g
r
a
p
h
 
–
 
V
B
E
 
i
s
 
V
1
.
 
 
B
o
t
t
o
m
 
g
r
a
p
h
 
–
 
C
j
 
i
s
 
q
1
[
i
e
]
/
(
d
V
1
/
d
t
)
.
**Base-Collector Capacitance** The following parameters are used to describe the reverse-bias junction capacitance of the Base-Collector junction: CJC B-C zero-bias depletion capacitance (in Farads). MJC B-C junction exponential factor. VJC B-C built-in potential (in Volts). To extract these parameters, a graph of the reverse-biased B-C junction capacitance (Cj) versus the voltage characteristics (VBC) is required. If a capacitance meter is not available, the example test circuit of the image below could be used to obtain the data. The image also shows example graphs obtained from such a circuit – plotting VBC and Cj against time respectively. From these graphs, the values for VBC and Cj at corresponding points in time can be easily read-off. [![Example circuit and graphs for reverse-bias B-C junction capacitance.](../../../reference-pics/image062.webp?VersionId=gyWqaN.8Fw7.GVqI64cbCV2pC1O582sW)](../../../reference-pics/image062.webp?VersionId=gyWqaN.8Fw7.GVqI64cbCV2pC1O582sW)
Example circuit and graphs for reverse-bias B-C junction capacitance. Data is entered into the Wizard as a series of data points obtained from the source graph. The example circuit in the image above is based on the equation: `I = C * (dv/dt)` Solving this equation for C gives: `C = I/(dv/dt)` The circuit produces a voltage ramp from the source V1. By calculating the slope of this ramp voltage the `dv/dt` part of the equation can be obtained. By taking the measured diode current and dividing it by the slope of the ramp voltage, the diode capacitance curve can be obtained. The two graphs in the image above relate to the circuit as follows:
 
 
T
o
p
 
g
r
a
p
h
 
–
 
V
B
C
 
i
s
 
V
1
.
 
 
B
o
t
t
o
m
 
g
r
a
p
h
 
–
 
C
j
 
i
s
 
q
1
[
i
c
]
/
(
d
V
1
/
d
t
)
.
**Collector-Substrate Capacitance** The following parameters are used to describe the reverse-bias junction capacitance of the Collector-Substrate junction: CJS Zero-bias collector-substrate capacitance (in Farads). MJS Substrate junction exponential factor. VJS Substrate junction built-in potential (in Volts). To extract these parameters, a graph of the reverse-biased C-S junction capacitance (Cj) versus the voltage characteristics (VCS) is required. If a capacitance meter is not available, the example test circuit of the image below could be used to obtain the data. The image also shows example graphs obtained from such a circuit – plotting VCS and Cj against time respectively. From these graphs, the values for VCS and Cj at corresponding points in time can be easily read-off. [![Example circuit and graphs for reverse-bias C-S junction capacitance.](../../../reference-pics/image064.webp?VersionId=ZDW6GoeZU3g9XNIQq8Wzdeb5RtbA.6Sk)](../../../reference-pics/image064.webp?VersionId=ZDW6GoeZU3g9XNIQq8Wzdeb5RtbA.6Sk)
Example circuit and graphs for reverse-bias C-S junction capacitance. Data is entered into the Wizard as a series of data points obtained from the source graph. The example circuit in the image above is based on the equation: `I = C * (dv/dt)` Solving this equation for C gives: `C = I/(dv/dt)` The circuit produces a voltage ramp from the source V1. By calculating the slope of this ramp voltage the `dv/dt` part of the equation can be obtained. By taking the measured diode current and dividing it by the slope of the ramp voltage, the diode capacitance curve can be obtained. The two graphs in the image above 24 relate to the circuit as follows:
 
 
T
o
p
 
g
r
a
p
h
 
–
 
V
C
S
 
i
s
 
V
1
.
 
 
B
o
t
t
o
m
 
g
r
a
p
h
 
–
 
C
j
 
i
s
 
q
1
[
i
s
]
/
(
d
V
1
/
d
t
)
.
**Transit Times** The following parameters are used to describe the transit time of the BJT: TF Ideal forward transit time (in seconds). TR Ideal reverse transit time (in seconds). To extract these parameters, the Wizard requires entry of the transistor's unity gain frequency (fT). This is the frequency at which the current gain of the transistor becomes unity. This data is typically found in manufacturer datasheets in the form of simple numerical data. fT is typically listed in the small signal characteristics area of a datasheet, and is also referred to as the Current Gain-Bandwidth Product, or Unity-Gain Bandwidth. The image below illustrates the appearance of this information in a manufacturer's datasheet. The value of interest in the image – the entry to be made into the Wizard – is 100MHz. ![Example tabular entry for Current Gain - Bandwidth Product.](../../../reference-pics/image067.webp?VersionId=72CjnVeuH1wjiHVnFF_NrJkhIbbCCxFp)
Example tabular entry for Current Gain - Bandwidth Product.
**Parameters not Extracted by the Wizard**
The following parameters are difficult to extract from measurement data and are not usually present in manufacturer's datasheets. They are neither extracted by the Wizard nor added to the resulting model file for a BJT. Although not present in the MDL file, SPICE still uses these parameters when simulating the BJT device – using their inherent default values. These defaults are included below for ease of reference.
| IRB |  | Current where base resistance falls halfway to its minimum value (in Amps). (Default = infinite). |
|---|---|---|
| RBM |  | Minimum base resistance at high currents (in Ohms). (Default = RB). |
| XTF |  | Coefficient for bias dependence of TF. (Default = 0). |
| VTF |  | Voltage describing VBC dependence of TF (in Volts). (Default = infinite). |
| ITF |  | High-current parameter for effect on TF (in Amps). (Default = 0). |
| PTF |  | Excess phase at freq=1.0/(TF*2PI)Hz (in Degrees). (Default = 0). |
| XCJC |  | fraction of B-C depletion capacitance connected to internal base node. (Default = 1). |
| XTB |  | Forward and reverse beta temperature exponent. (Default = 0). |
| EG |  | Energy gap for temperature effect on IS (in eV). (Default = 1.11). |
| XTI |  | Temperature exponent for effect on IS. (Default = 3). |
| KF |  | Flicker noise coefficient. (Default = 0). |
| AF |  | Flicker noise exponent. (Default = 1). |
| FC |  | Coefficient for forward-bias depletion capacitance formula. (Default = 0.5). |
| TNOM |  | Parameter measurement temperature (in ˚C). (The default value for this parameter is equal to the value entered for the TNOM parameter on the SPICE Options page of the Analysis Setup dialog. This entry is 27˚C by default). |
You can of course add any of these parameters into the MDL file, manually, specifying the values you wish to be used as required.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.