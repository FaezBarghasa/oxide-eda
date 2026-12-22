# Design Rule Management with the Constraints Editor

_Source: https://www.altium.com/documentation/altium-designer/pcb/constraints-editor_

**Do I have the Constraints Editor or the Constraint Manager?**
Note that if the **Constraint Management** option was enabled in the *Create Project* dialog when a PCB project was created, the [Constraint Manager](/documentation/altium-designer/sch-pcb/constraint-manager) is used to define design constraints for that project. In this case, the *PCB Rule and Constraints Editor* dialog, and hence, the *Constraints Editor* described on this page, will **not** be available in the PCB editor. Otherwise, only the previous approaches to define design constraints ( [design directives](/documentation/altium-designer/schematic/directives#pcb_related_directives) and the *PCB Rule and Constraints Editor* dialog / *Constraints Editor* ) can be used.
To quickly check which approach to defining design constraints is used in the current PCB project, open the project's PCB document, click the **Design** main menu, and check which command is available:
Constraint Manager – the Constraint Manager is used for this project.
Rules – the PCB Rule and Constraints Editor dialog is used for this project. From this dialog, you can switch to the Constraints Editor described on this page.
The *Constraints Editor* is a document-based user interface that offers an alternative approach for viewing, creating, and managing the design constraint rules used for your PCB layouts. The editor is arranged into six selectable rule sections of increasing priority – **Nets** , **Diff Pairs** , **xSignals** , **Polygons** , **Components,** and **Advanced** . In this arrangement, the first five sections ( **Nets** to **Components** ) represent a design object view of the rules, while the **Advanced** view section applies to more complex rules (typically using queries) that cannot be expressed as the simpler design object-orientated rules.
[![The Constraints Editor – an alternative approach for managing design rules.](../../../reference-pics/ConstraintsManager.webp?VersionId=Rv67f0TTEiksQ2BHRMBLnOhHLYGuWofF)](../../../reference-pics/ConstraintsManager.webp?VersionId=Rv67f0TTEiksQ2BHRMBLnOhHLYGuWofF)
The *Constraints Editor* – an alternative approach for managing design rules.
The *Constraints Editor* is accessed by clicking the **Switch to Document View** button in the *PCB Rules and Constraints Editor* dialog.
[![Switching to the Constraints Editor view from the PCB Rules and Constraints Editor dialog.](../../../reference-pics/SwitchDocView.webp?VersionId=4vADlUo1tcMnPyWRGqY6viEWgkpGu_VO)](../../../reference-pics/SwitchDocView.webp?VersionId=4vADlUo1tcMnPyWRGqY6viEWgkpGu_VO)
Switching to the *Constraints Editor* view from the *PCB Rules and Constraints Editor* dialog.
Click the **Switch to Dialog View** button in the editor's *Properties* panel to return to the *PCB Rules and Constraints Editor* dialog.
![Switching back to the PCB Rules and Constraints Editor dialog from the Constraints Editor view.](../../../reference-pics/SwitchtoDialog.webp?VersionId=DT0V4JJwrNQTMGOWOa.cDLTS5oe9EgLl)
Switching back to the *PCB Rules and Constraints Editor* dialog from the *Constraints Editor* view.
Alternatively, use the **Tools » Switch to Dialog View** command from the main menus.
Are the
Switch to Dialog View
button and command not available? Check if you use the
Constraint Manager
instead of the
Constraints Editor
–
learn more
.
Some of the advantages of using the editor are:
Using a document-based presentation interface rather than a dialog allows the PCB editor and its associated functions to remain active and accessible.
A shift from query-based rule scoping to an applied object type matching simplifies constraint rule creation.
Rule priority is automatic, based on the natural hierarchy of design objects.
Interactive rule validation checking for detecting common syntax, assignment and scoping errors.
## Constraint Rule Types
In the *Constraints Editor* , existing rules that feature more complex query expressions in their matching scope are considered **Advanced Rules** (or Custom Rules), while simpler rules are re-expressed as the object-type **Basic Rules** , i.e. rules based on the type of design objects being checked.
Most rules in the Advanced (query-based) format can be converted to the simpler Basic rules by dragging and dropping the rule onto the **Basic Rules** listing or by selecting the **Move Custom Rule to Basic** option from the Advanced rule's right-click menu (or use the **Tools » Convert » Migrate Advanced Rules to Basic** command from the main menus). After launching the command, the *Migration of Advanced Rules to Basic* dialog will appear, which will provide information about how many basic rules can be migrated before asking you to confirm the migration. When converted, the advanced rule's query-based scope will be interpreted to the basic rule's object type qualification.
[![Query-based Advanced rules can be converted to simpler Basic rules.](../../../reference-pics/AdvancedRuleToBasic.webp?VersionId=.pL_jArdvpvovj4hLtvDuSyahQbipP2f)](../../../reference-pics/AdvancedRuleToBasic.webp?VersionId=.pL_jArdvpvovj4hLtvDuSyahQbipP2f)
Query-based Advanced rules can be converted to simpler Basic rules.
## Rule Prioritization
In general, the priority of Rules is dealt with automatically by the system. This is indicated by the arrangement of the rules view buttons in the interface, which are positioned by rule priority from left to right – **Nets** having the lowest priority.
Advanced (or Custom Created) rules take precedence over the sequence of Basic object rules and can be manually reordered within the Advanced view by dragging their entries up or down.
Conversely, Basic rules are automatically prioritized by the system based on the design object type as indicated by the object sections ( Nets to Components ) in the document interface.
Within each of the (Basic) object rule sections, the priority is ordered from All (lowest) to Object Class to Object (highest), and by inference, rules with an All scope that have been converted to Basic rules will have the lowest priority.
To set an explicit priority for a Basic rule, right-click on the rule, select the Move Basic Rule to Advanced option (or use the Tools » Convert » Migrate Basic Rules to Advanced command from the main menus). After launching the command, the Migration of Basic Rules to Advanced dialog will appear, which will provide information about how many basic rules can be migrated before asking you to confirm the migration. Manually set its priority position in the Advanced view. This applies to rules other than those with an All scope, for example, in the Nets view, a rule with a Net Class or Net scope specified can be converted (moved) to an Advanced rule.
## New Custom Constraint Rule
Creating a new rule in the editor's default **Advanced** mode (as indicated and selected using the ![](../../../reference-pics/AD-But_ConstraintsManagerAdvanced.webp?VersionId=jwXY8bDe_nLP3RxrI7XsIGgucAjYFoCe) button) is similar to constructing a rule in the *PCB Rules and Constraints Editor* dialog. Select **Add Custom Rule** from the right-click context menu (or use the ![](../../../reference-pics/AD-But_NewConstraint.webp?VersionId=l2x7DuTNzedN1t5sgyRJSn2LmLzUjeib) button or the **Edit » Add Constraint** command from the main menus), add a query-based matching scope if required ( ![](../../../reference-pics/Dots_AD18.webp) ) then enter the constraint parameters in the column grid or the lower graphical representation.
[![Create your own custom constraint rule](../../../reference-pics/NewCustomRule.webp?VersionId=gEG2NoaBFp8iUBEzIfUhPpohMvPsDHYS)](../../../reference-pics/NewCustomRule.webp?VersionId=gEG2NoaBFp8iUBEzIfUhPpohMvPsDHYS)
Create your own custom constraint rule
To simplify the repeated process of creating advanced/custom type rules, the *Constraints Editor* allows you to store query-based object matching scopes in the *Scopes Library* dialog (access by clicking ![](../../../reference-pics/Dots_AD18.webp) in the **Object Match** column then selecting **Export to Library** or by clicking the **Edit Library** button in the **Scopes Library** region of the **Advanced constraints options** mode of the *Properties* panel). The library is presented in the *Properties* panel where custom scopes can be imported, managed and exported for reuse in other custom constraint rules. The use of a library-based scope in a rule is indicated by an icon in the rule's **Object Match** column entry.
[![Use the scopes library to simplify creating of custom rules.](../../../reference-pics/ScopeLibrary.webp?VersionId=jmDxeqRz.fUegE0WiQdUf7tnb9wtV_xd)](../../../reference-pics/ScopeLibrary.webp?VersionId=jmDxeqRz.fUegE0WiQdUf7tnb9wtV_xd)
Use the scopes library to simplify creating of custom rules.
**Options and Controls of the Scopes Library Dialog**
Scope - lists all the scopes that have been defined.
Expression - displays the expression defined for the associated scope.
- opens the Query Helper dialog , which helps write search expressions.
- opens the Query Builder dialog , which helps create a query.
Update - use to update the rule in the Constraints Editor . This option is only available and accessible if a change has been made.
Import - use to import the selected scope to the Constraints Editor . This option is only available and accessible if a scope is selected in the dialog that is not already in the Constraints Editor .
Once a library-based scope has been applied to a rule, you can use the Object Match (scope) field's menu to remove the scope entry ( Clear Scope ) or revert the scope back to its query-based format ( Detach Scope ).
Also note that the Scopes Library itself can be exported as a custom scope XML file, which can then be used to populate the Scopes Library of another Altium Designer installation.
Drag and drop a rule to a different position in the listing to change its priority. Custom Rules adopt the highest priority. Note that the priority order of Basic (object) rule entries is automatically determined by their inherent hierarchy.
To delete the currently selected rule, right-click it and select Remove Rule or choose Edit » Remove Constraint from the main menus.
Select File » Save to PCB (shortcut: Ctrl+S ) to save the constraints document file to the PCB project.
Design rules can be exported from and imported to the *Constraints Editor* . This allows you to load your favorite rule definitions between different designs. Use the **File » Export To File** command to save a PCB Rule File ( `*.rul` ). Use the **File » Import From File** command to load an existing *.rul PCB Rule File. In both cases, the *Choose Design Rule Type* dialog will open, which allows you to choose the design rule(s) to export/import.
## Design Object Constraint Modes
To take a simpler design-object orientation approach to constraint rule creation, select a suitable object mode button at the top of the rules grid to change from the default Advanced mode. Conceptually, these modes present a more integrated rule interface that focuses on constraining (limiting) how design objects can be applied rather than the creation of breakable design rules. The positional sequence of the design object buttons relates to increasing object complexity (and rule priority), from basic **Nets** (and classes) to unified **Components** up to the **Advanced** mode.
When in **Advanced** mode ( ![](../../../reference-pics/AD-But_ConstraintsManagerAdvanced.webp?VersionId=jwXY8bDe_nLP3RxrI7XsIGgucAjYFoCe) ) , the rules are grouped by type, such as the basic `Via` and `Width` constraint rules shown in the below images. Further rule specificity can be created by adding a further rule and/or including a query language element.
[![In Advanced mode of the Constraints Editor, rules are grouped by type.](../../../reference-pics/StandardRule1.webp?VersionId=vjQ0mpJyIj3EshBnTEBf1ifmGrFOd5.5)](../../../reference-pics/StandardRule1.webp?VersionId=vjQ0mpJyIj3EshBnTEBf1ifmGrFOd5.5)
In **Advanced** mode of the *Constraints Editor* , rules are grouped by type.
Conversely, the object-orientated views ( **Nets** to **Components** ) organize the rules by design objects (e.g., **Nets** ) or classes (e.g., **Net Class** ) and as a result, provide a direct overview of how the rules apply to the design. To see an overview of rules that apply to an object type, select an object or class in the left column to see all associated rules, or select **All** to see all rules associated with the object type. The below example shows the overview of rules associated with **Nets** ( ![](../../../reference-pics/AD-But_ConstraintsManagerNets.webp?VersionId=xMRw.s.rzBXFY0KJs.5qpGm36pGsD_Vs) ).
[![In the object-oriented views of the Constraints Editor, rules are grouped by design objects.](../../../reference-pics/NetObjects-Overview1.webp?VersionId=E4D88ntPzHCvGeQG5_jpZE_qGgE91dsI)](../../../reference-pics/NetObjects-Overview1.webp?VersionId=E4D88ntPzHCvGeQG5_jpZE_qGgE91dsI)
In the object-oriented views of the *Constraints Editor* , rules are grouped by design objects.
When using the design object orientated approach, for example, with the **Nets** object type selected as shown below, the basic Via and Width rules are integrated into one composite entry. The grid layout also offers provision for more constraints to be added by (Net) object and class.
[![An object-oriented view displays constraints of the selected object type.](../../../reference-pics/NetObjectConstraint1.webp?VersionId=J9DvtFxKpWkSS873BB70SEZUS90lTG_Q)](../../../reference-pics/NetObjectConstraint1.webp?VersionId=J9DvtFxKpWkSS873BB70SEZUS90lTG_Q)
An object-oriented view displays constraints of the selected object type.
Adding further, more specific constraints in this example requires only that a **Net** or **Net Class** is selected and suitable values entered in the grid cells that correspond to the desired type of constraint rule. As shown below, a larger Via size has been permitted for `Power` nets (defined by its class), and an increased maximum track width is assigned to the `5V` supply rail net. In effect, four rules are encompassed in one simple grid view, i.e. a width constraint for the 5V net, a width constraint for all other nets, a Via size constraint for the Power nets, and a Via size constraint for all other net classes.
[![Add more specific constraints for different objects and their groups (for example, nets and net classes).](../../../reference-pics/NetRules1.webp?VersionId=XcF2ir4nOExL3oWaxggXsQQDJ3T3KRek)](../../../reference-pics/NetRules1.webp?VersionId=XcF2ir4nOExL3oWaxggXsQQDJ3T3KRek)
Add more specific constraints for different objects and their groups (for example, nets and net classes).
Use the ![](../../../reference-pics/AddRule.webp?VersionId=JZLJZORE40i3jG1sKfKyn6NJmZMnn14m) button to add a variation of the currently selected constraint rule, such as in the example shown below, where an additional `5V` net rule sets a preferred width for the `Bottom` layer.
[![Variations of a selected constraint can be added.](../../../reference-pics/NetRulesVariation.webp?VersionId=qoz2cOa86zD.zITaqs5VXyEXWFF3yV_h)](../../../reference-pics/NetRulesVariation.webp?VersionId=qoz2cOa86zD.zITaqs5VXyEXWFF3yV_h)
Variations of a selected constraint can be added.
Note that the availability of rule types within the grid entries is set by the available columns, which is, in turn, specified by those enabled in the *Properties* panel **Rule Visibility** listing. For example, enabling the **Clearance** entry in the **Rule Visibility** list will add the **Clearance** column to the Nets object type, as shown below. Adding an applicable clearance rule then involves just entering a net or class scope and suitable distance parameters.
[![Select the rules to be displayed in an object-oriented view.](../../../reference-pics/NetRulesVariationClearance.webp?VersionId=kLRC9W2nqowDvntaQLMvgGlTQtgQG3ID)](../../../reference-pics/NetRulesVariationClearance.webp?VersionId=kLRC9W2nqowDvntaQLMvgGlTQtgQG3ID)
Select the rules to be displayed in an object-oriented view.
## Rule Validation
The validity of all active rules can be checked in the **Rules/Constraints Checks** region of the *Properties* panel by clicking the ![](../../../reference-pics/AD-But_RuleCheck.webp?VersionId=yAuuUkBowTR.HU2udGjPaNTilJvR7eZB) button. This action detects rules for likely errors such as duplicated rules, rules of the same scope with different values, rules with overlapping class members (such as nets), and rules with unresolved scopes. Each violation type entry can be expanded to show its violating rule(s), which when selected, will open the specific rule entry.
[![Check the validity of rules currently defined in the Constraints Editor.](../../../reference-pics/RuleConstraintCheck1.webp?VersionId=KjkzjO1ghGJUjXiKcU0DMPbL1qJogVBZ)](../../../reference-pics/RuleConstraintCheck1.webp?VersionId=KjkzjO1ghGJUjXiKcU0DMPbL1qJogVBZ)
Check the validity of rules currently defined in the *Constraints Editor* .
To run rule validation, you can also use the **Tools » Run Rules Validation Check** command from the main menus
## Rule Violations
Enabled design constraint rules are applied to the current board design through a range of mechanisms, such as live [Online Design Rule Checking](/documentation/altium-designer/pcb/drc#using-online-drc) , the batch [Design Rule Checker](/documentation/altium-designer/pcb/drc#using-batch-drc) or selectively run from the [PCB Rules And Violations panel](/documentation/altium-designer/pcb/drc/interrogating-resolving-design-violations#pcb_rules_and_violations_panel) . Violations of those constraint Rules – where the specified and scoped limits are exceeded – are indicated through board graphics, panel entries and reports, as well as alert icons in the *Constraints Editor* . Additionally, as a bonus, violations can be inspected, analyzed and corrected while the *Constraints Editor* is open thanks to its design document (rather than dialog) format.
[![The Constraints Editor provides feedback on the rules under violation.](../../../reference-pics/ConstraintRuleViolations.webp?VersionId=QrTEL3IWuMJ1Uf9R8h7Us1LiJkiq3BDe)](../../../reference-pics/ConstraintRuleViolations.webp?VersionId=QrTEL3IWuMJ1Uf9R8h7Us1LiJkiq3BDe)
The *Constraints Editor* provides feedback on the rules under violation.
## Properties Panel
When the *Constraints Editor* is currently active, the *Properties* panel presents the **Document Options** mode (or the **Advanced constraints options** mode in the editor's **Advanced** mode).
The following collapsible sections contain information about the options and controls available:
**Actions**
![](../../../reference-pics/Pnl_Properties_ConstraintsEditor_Actions_AD22.webp?VersionId=GiycVRxCBXYZpeMQos7hJvaMLI_iTbYR)
Switch to Dialog View – after launching the command, the view mode will change from Document View to Dialog View , which opens the PCB Rules and Constraints Editor dialog.
**General**
![](../../../reference-pics/Pnl_Properties_ConstraintsEditor_General_AD22.webp?VersionId=gTYwXGoHWqycs6CnUvoGRnMZGF5WHBHy)
Show Default Values (in the Document Options mode only) – when enabled, applicable default values will be shown for all entries in the editor's grid area as faint text.
Units – use to select the measurement unit as desired. The measurement units can also be selected using the Tools » Measurement Units menu.
**Cross Probe View Settings**
![](../../../reference-pics/ConstraintsManagerCrossProbe_21_0.webp?VersionId=mQ7Oc2vTt5JHSP7.srtJpJHTbAZtid4F)
Select – when enabled, the filtered objects will be selected in the design space.
Zoom – when enabled (default), the filtered objects will be zoomed and centered (where possible) in the design space. Use the Zoom Level button to adjust the zoom factor that will be used to zoom in on filtered objects.
Normal / Mask / Dim drop-down – provides options for visibly contrasting filtered and unfiltered objects within the design space.
 
 
N
o
r
m
a
l
 
–
 
f
i
l
t
e
r
e
d
 
o
b
j
e
c
t
s
 
a
r
e
 
v
i
s
i
b
l
e
 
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
 
s
p
a
c
e
 
a
n
d
 
t
h
e
 
a
p
p
e
a
r
a
n
c
e
 
o
f
 
u
n
f
i
l
t
e
r
e
d
 
o
b
j
e
c
t
s
 
r
e
m
a
i
n
s
 
u
n
c
h
a
n
g
e
d
.
 
 
M
a
s
k
 
–
 
f
i
l
t
e
r
e
d
 
o
b
j
e
c
t
s
 
a
r
e
 
h
i
g
h
l
i
g
h
t
e
d
 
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
 
s
p
a
c
e
 
w
i
t
h
 
a
l
l
 
o
t
h
e
r
 
o
b
j
e
c
t
s
 
m
a
d
e
 
m
o
n
o
c
h
r
o
m
e
.
 
 
D
i
m
 
–
 
f
i
l
t
e
r
e
d
 
o
b
j
e
c
t
s
 
a
r
e
 
h
i
g
h
l
i
g
h
t
e
d
 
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
 
s
p
a
c
e
 
w
i
t
h
 
a
l
l
 
o
t
h
e
r
 
o
b
j
e
c
t
s
 
r
e
t
a
i
n
i
n
g
 
t
h
e
i
r
 
c
o
l
o
r
s
 
b
u
t
 
s
h
a
d
e
d
.
**Rule Visibility**
![](../../../reference-pics/Pnl_Properties_ConstraintsEditor_RuleVisibility_AD22.webp?VersionId=KGm9Lyd4xE20nXf0HHvmELJS9XEHc6D8)
This region of the *Properties* panel is available only in its **Document Options** mode.
Grid – use to configure the availability of rule types within the editor's grid region.
**Scopes Library**
![](../../../reference-pics/Pnl_Properties_ConstraintsEditor_ScopesLibrary_AD22.webp?VersionId=_HylcYAnZKuShtO0sEdQakvWHAjc3QOQ)
This region of the *Properties* panel is available only in its **Advanced constraints options** mode.
Scope – lists all the scopes that have been defined.
Query – displays the queries defined for the associated scope.
Import – use to import the selected scope to the Constraints Editor . This option is only available and accessible if a scope is selected in the dialog that is not already in the Constraints Editor .
Export – use to export the selected scope to the Constraints Editor .
Edit Library – use to open the Scopes Library dialog, where you may store query-based object matching scopes. custom scopes can be imported, managed and exported for reuse in other custom constraint rules.
**Rules/Constraints Checks**
![](../../../reference-pics/Pnl_Properties_ConstraintsEditor_RuleConstraintsChecks_AD22.webp?VersionId=TswE12sGuMxqw3GyR_zw28oYKbq_TTqW)
**Check** – use to begin Design Rule Checking (DRC). Violations of constraint rules (i.e. when the specified and scoped limits are exceeded) will automatically be indicated in the last column of the individual rule that is in violation denoted by ![](../../../reference-pics/exclamation_icon.webp?VersionId=JetxfASLRZcnVTWkzAIjp_o7dxZKLKEH) once the DRC is complete. The total number of violations is shown in the top-right of the editor next to the ![](../../../reference-pics/exclamation_icon.webp?VersionId=JetxfASLRZcnVTWkzAIjp_o7dxZKLKEH) . You can also use the **Tools » Run DRC Rules Check** from the main menus to run the DRC.
## Checking Rule Application
The *Constraints Editor* includes a cross-probe feature that will show a constraint rule's object scope by visually highlighting the net and connections in the corresponding PCB layout. To cross probe to any rule in the editor's grid listing, right-click on its entry then choose the **Cross Probe** option from the context menu or select **Cross Probe** from an advanced rule's ![](../../../reference-pics/Dots_AD18.webp) menu.
Set the **Cross Probe View Settings** (the **Zoom** and **Select** options) in the *Properties* panel and use the PCB editor **Clear Filter** option to reset cross probe highlighting.
![Cross-probe to the object under the scope of a rule from the Constraints Editor.](../../../reference-pics/ConstaintXprobe_static.webp?VersionId=ZWbpD14dLfj56ijRloNoxOq9vtM3_6TL)
Cross-probe to the object under the scope of a rule from the *Constraints Editor* .
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.