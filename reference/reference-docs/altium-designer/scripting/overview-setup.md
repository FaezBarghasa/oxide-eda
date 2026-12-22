# Overview & Setup of the Scripting System

_Source: https://www.altium.com/documentation/altium-designer/scripting/overview-setup_

The Altium Designer scripting system provides all the tools and features needed to create scripts that automate tasks in the software.
The script editor, debugger, and scripting panels work together to help you write and debug your scripts easily. A script can be run directly from the script editor or assigned to a menu, toolbar, or hotkey so that it can be applied to the current document – such as a PCB Layout – at any time.
[![Altium Designer showing Script Code and Form windows with the Object Inspector, Code Explorer, and Tool Palette panels.](../../../reference-pics/ScriptCodeandForm_20-1.webp)](../../../reference-pics/ScriptCodeandForm_20-1.webp)
Altium Designer showing Script Code and Form windows with the *Object Inspector* , *Code Explorer* , and *Tool Palette* panels.
## Scripting System Features
The scripting system is composed of two main parts – the editor and the debugger. The main features are as follows:
**Project access** – Scripts can be saved in a script or design project. Routines from any script in a project are accessible to other scripts within the same project.
**Scripting Editor** – The scripting editor features a dedicated text editor with a range of options to set up the editing environment and syntax coloring.
**Scripting Panels** – The scripting system features a number of panels that help you code and debug scripts quickly.
**Scripting Debugger** – If a script has an error when it is being executed, a dialog appears with a concise error message. You have the ability to preview variables in the Watches window, trace code and control the execution of the script with the Script Debugger.
**Scripting Languages** – Scripts can be created in DelphiScript and if enabled as a legacy language, VBScript.
The default scripting language is set to DelphiScript. You can open and run existing scripts written in VBScript and JavaScript (Jscript). In order to be able to create new scripts written in VBScript, you must enable the `Legacy.Scripts.SupportOldLanguages` option in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
Documentation for scripting API can be found here: [Scripting API Objects](/documentation/altium-designer/script-api-objects) . Please note that this documentation was last updated for an older version of Altium Designer. While many of the principles and approaches will remain the same, be aware that interfaces, objects, methods, properties, and the like will have changed since then, and will not reflect the entirety of those found in later versions of the software.
### Script Units and Forms
Script Projects support two script document types – Script Units and Script Forms. Script Units allow you to write standalone procedures and functions. Script Forms allow you to build dialogs with controls and event handlers, as well as procedures and functions.
A Script Unit can use the X2 Application Programming Interface (API) to modify or manipulate design objects on a design document. A Script Form hosts controls as a user interface and harnesses the X2 API to provide script dialogs that act on active design documents.
A Script Form is a visual form unit that is supported by the script. When a form is active, it represents a dialog window.
A Script Form has two views – the Script Code view and the Script Form view. The Script Code view contains event handlers and procedures/functions. The Script Form view represents a dialog form (of different types) and has controls along with their associated event handlers.
A Script Form has two associated files. A *.pas file that contains has event handlers and procedures/functions, and a *.dfm file that has details of the script form itself along with its components and their locations.
A component is a visual or non-visual control object (placed from the Tool Palette panel ) that accepts input from a user, such as a mouse click or a sequence of entered characters. During design, the Object Inspector panel can be used to manipulate components on a Script Form. The components can be used in any Script Form in any language set supported by the Scripting system.
A component (control object) has methods, properties, and events that can be used by a Script Form.
 
 
M
e
t
h
o
d
s
 
a
r
e
 
t
h
e
 
a
c
t
i
o
n
s
 
a
n
 
o
b
j
e
c
t
 
c
a
n
 
p
e
r
f
o
r
m
.
 
 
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
 
r
e
p
r
e
s
e
n
t
 
t
h
e
 
d
a
t
a
 
c
o
n
t
a
i
n
e
d
 
i
n
 
t
h
e
 
o
b
j
e
c
t
 
t
h
a
t
 
c
a
n
 
b
e
 
a
c
c
e
s
s
e
d
 
o
r
 
m
o
d
i
f
i
e
d
.
 
 
E
v
e
n
t
s
 
a
r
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
 
o
n
 
a
 
S
c
r
i
p
t
 
F
o
r
m
 
c
a
n
 
r
e
a
c
t
 
t
o
.
A Script Form has event handlers that process captured conditions, such as when a form button is clicked.
Scripting documentation mainly focuses on the DelphiScript language set. The DelphiScript language set is based on Embarcadero DelphiScript technology. For information on the differences between DelphiScript and Object Pascal (used in Delphi), refer to the [DelphiScript](/documentation/altium-designer/scripting/delphiscript/support) reference document.
## Altium Designer Script Examples
Example and reference scripts are a helpful resource for understanding how object interfaces, methods, processes, properties, and components are applied in scripts. They can also be used as the basis for your own script projects.
Legacy reference designs, built at the launch of Altium Designer 10, can be downloaded
here
. These include a number of simulation and scripting examples. Keep in mind that these are legacy, and are not updated.
For information on other script examples, refer to the
Script Examples Reference
. For a practical rundown on working script examples in Altium Designer, refer to
Writing Scripts
and
Script Example Analysis
.
### Running an Example
To quickly run a script example in Altium Designer, first open an example project or an individual script file from one of the example script folders – for example, the simple 'Hello World' project ( `HelloWorld.PRJSCR` ) from the `Scripts\Delphiscript Scripts\General` folder.
Script examples will be available in the extracted zip downloads folder.
[![The DelphiScript Hello World project open in the Projects panel.](../../../reference-pics/Projectspanel_DelphiScript_20-1.webp)](../../../reference-pics/Projectspanel_DelphiScript_20-1.webp)
The DelphiScript Hello World project open in the *Projects* panel.
The project contains two versions of the 'Hello World' script, where the second ( `H elloWorlDialog.pas` ) demonstrates the basic use of a Form unit. Double-click a script name to open and inspect the script in the editor – note that a script can be run without it being open in the editor.
To run one of the scripts, select **File » Run Script** from the main menus, then choose an available script procedure from the *Select Item To Run* dialog. When a version is run, a dialog will open to display the message.
[![The quick and simple way to run an example script.](../../../reference-pics/RunScript_AD20-1.webp)](../../../reference-pics/RunScript_AD20-1.webp) The quick and simple way to run an example script.
## Scripting System Setup
### Preferences
The default preferences settings for the scripting system can be configured in the [Preferences](/documentation/altium-designer/preferences) dialog, which is accessed by clicking on the ![](../../../reference-pics/PreferencesAccessControl.webp) control button at the top-right of the design space.
#### General Preferences
The [Text Editors – General](/documentation/altium-designer/preferences/text-editors#general_text) page of the *Preferences* dialog allows you to set up your script editing requirements, such as the string search behavior, how lines are tabbed and indented, how keys are mapped, and a number of other advanced options.
[![](../../../reference-pics/TextEditors_General_AD20-1.webp)](../../../reference-pics/TextEditors_General_AD20-1.webp)
The **Text Editors – General** page of the *Preferences* dialog
#### Color Preferences
The [Text Editors – Colors](/documentation/node/253322078041#colors) page of the *Preferences* dialog allows you to configure the Script Editor's syntax coloring for the scripting language of your choice, and set up the color of the elements within the script editor. For example, black for the background, white for the comment keywords, and so on.
[![The Text Editors – Colors page of the Preferences dialog](../../../reference-pics/TextEditors_Colors_AD20-1.webp)](../../../reference-pics/TextEditors_Colors_AD20-1.webp)
The **Text Editors – Colors** page of the *Preferences* dialog
#### Display Preferences
The [Text Editors – Display](/documentation/altium-designer/preferences/text-editors#display_text) page of the *Preferences* dialog allows you to configure the visual features of scripts, such as displaying right margins and line numbers, syntax highlighting and code outlining.
[![The Text Editors – Display page of the Preferences dialog](../../../reference-pics/TextEditors_Display_AD20-1.webp)](../../../reference-pics/TextEditors_Display_AD20-1.webp)
The **Text Editors – Display** page of the *Preferences* dialog
#### Global Projects Preferences
The [Scripting System – Global Projects](/documentation/altium-designer/preferences/scripting-system#global_projects) page of the *Preferences* dialog list script projects that are available (installed). Script projects can be installed, removed, or reordered.
[![The Scripting System – Global Projects page of the Preferences dialog](../../../reference-pics/ScriptingSystem_GlobalProjects_AD20-1.webp)](../../../reference-pics/ScriptingSystem_GlobalProjects_AD20-1.webp)
The **Scripting System – Global Projects** page of the *Preferences* dialog
#### Form Designer Preferences
The [Scripting System – Form Designer](/documentation/altium-designer/preferences/scripting-system#form_designer) page of the *Preferences* dialog provides the grid and component designator options for a scripting form document.
[![The Scripting System – Form Designer page of the Preferences dialog](../../../reference-pics/ScriptingSystem_FormDesigner_AD20-1.webp)](../../../reference-pics/ScriptingSystem_FormDesigner_AD20-1.webp)
The **Scripting System – Form Designer** page of the *Preferences* dialog
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.