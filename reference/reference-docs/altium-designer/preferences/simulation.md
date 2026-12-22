# Simulation Preferences

_Source: https://www.altium.com/documentation/altium-designer/preferences/simulation_

The **Simulation** category of the *Preferences* dialog provide access to preferences relating to features and functionality of simulation.
## General
The **Simulation – General** pa ge of th e *Preferences* dialog is used to define the default model path for circuit simulation models and to select the default simulator. To find the simulation models, the software will first search the current project's folder, and then search the desired location for referenced simulation models.
[![The Simulation – General page of the Preferences dialog](../../../reference-pics/Prefs_Simulation_General_AD24_3.webp)](../../../reference-pics/Prefs_Simulation_General_AD24_3.webp)
The **Simulation – General** page of the *Preferences* dialog
##### Directories
**Model Path** – click the folder icon to open a dialog to search for and select the target folder that contains the simulation models. The `SPICE Models` folder specified in this field by default resides in the Mixed Simulation extension's default installation `Library` folder: *Altium Designer Develop / Altium Designer Agile:* `\ProgramData\Altium\Altium Designer <Solution> <GUID>\Extensions\Mixed Simulation\Library` *Altium Designer:* `\ProgramData\Altium\Altium Designer <GUID>\Extensions\Mixed Simulation\Library` The folder includes a folder of Analog Devices' SPICE models.
**Show in Components Panel** – enable to make the **SPICE Libraries** category available in the [Components panel](/documentation/altium-designer/schematic/searching-placing-components) . The libraries in the specified **Model Path** folder will be listed in this category. The category structure reflects the structure of the specified folder.
##### Simulators
Use the drop-down to select the desired default simulator.
##### Miscellaneous
Always Generate Model Symbol for Manufacturer Part Search Panel Using Simulation Model Description – when this option is enabled, schematic symbols being placed from the Manufacturing Part Search panel to a schematic sheet will always be generated based on the simulation model description of the selected component.
Enable Simulation Generic Components Library – enable to make the Simulation Generic Components library available in the Components panel .
## Mixed Sim
The **Simulation - Mixed Sim** page of the *Preferences* dialog is used to configure options for the location of SimCode models and the display of detailed information about the simulation process.
![The Simulation – Mixed Sim page of the Preferences dialog](../../../reference-pics/Sim_Mixed_Sim_Prefs.webp?s10832d1759445391401)
The **Simulation – Mixed Sim** page of the *Preferences* dialog
For more information about simulations, see
Analyzing Your Design using Circuit Simulation
.
The **Mixed Simulation** extension must be installed in order to access this page. This extension is installed with Altium Designer by default. It can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
##### Directories
**SIMCODE Output** - use the browse folder icon to search for and specify the folder to where you want the compiled SimCode models to be written.
This option is accessible only if the
Create compiled SIMCODE output file
option is enabled.
##### Options
**Always load error files** - enable to always load the error file when there are errors during simulation.
**Create compiled SIMCODE output file** - enable to generate the compiled SimCode model file after simulation. The model is written to the folder defined in the **SIMCODE Output** field.
**Show hints** - enable to show hints in the *Messages* panel during simulation.
**Show warnings** - enable to show warnings in the *Messages* panel during simulation.
**Show locations of models found** - enable to show in the *Messages* panel where the models were found during simulation.
**Default SimView Setup** - use the drop-down to select the default setup configuration.
## SIMetrix Interface
The **Simulation - SIMetrix Interface** page of the *Preferences* dialog allows you to decide how you would like to display the graph results.
![The Simulation – SIMetrix Interface page of the Preferences dialog](../../../reference-pics/Sim_SIMetrix_Prefs.webp?s12690d1759445478225)
The **Simulation – SIMetrix Interface** page of the *Preferences* dialog
Retired documentation regarding circuit simulation using SIMetrix and SIMPLIS in Altium Designer can be found here: [SIMetrix-SIMPLIS Circuit Simulation](/documentation/altium-designer/simulation-simetrix-simplis) .
The **SIMetrix/SIMPLIS Interface** extension must be downloaded in order to access this page. It can be downloaded or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
##### SIMetrix/SIMPLIS Location
**SIMetrix/SIMPLIS installation location** - use the browse folder icon to search for and choose the directory in which you installed SIMetrix/SIMPLIS. You can use the **Auto Detect** button to automatically find the directory.
##### Options
**Clear existing graph sheets and group data before running a new simulation** - enable to clear all existing graph sheets and group data before running a new simulation.
**Display graph sheets in SIMetrix instead of Altium Designer** - enable to view the results of your simulations in SIMetrix rather than in the software.
**Always load error files** - enable to always load any error files.
**Show hints** - enable to show hints.
**Show warnings** - enable to show warnings.
**Show locations of models found** - enable to show the locations of found models.
**Default SimView Setup** - use the drop-down to select the default setup configuration.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.