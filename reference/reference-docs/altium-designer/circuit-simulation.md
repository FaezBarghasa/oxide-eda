# Analyzing Your Design Using Circuit Simulation

_Source: https://www.altium.com/documentation/altium-designer/circuit-simulation_

[![](../../reference-pics/Circuit_Waveforms2.webp?VersionId=ocASDCcEYy2PgWWQmB5bOFG8190y4tJ9)](../../reference-pics/Circuit_Waveforms2.webp?VersionId=ocASDCcEYy2PgWWQmB5bOFG8190y4tJ9)
Circuit simulation allows you to explore your ideas before committing to manufacture. Concepts can be verified, and the circuit can be tuned quickly and accurately. Circuit simulation also gives you the opportunity to perform measurements that may not be physically possible on the workbench.
The main purpose of simulating the function of an electronic device is to represent and analyze the performance of the design. It is impossible to imagine the design of even the simplest device without the capabilities that simulation offers. Using simulation software makes it possible to analyze all modes of the device being designed without possible damage, to determine parameters and characteristics that are difficult to measure in real conditions, and to perform measurements that might otherwise require the use of expensive measurement equipment.
SPICE (Simulation Program with Integrated Circuit Emphasis) was developed as an open-source software package, which has led to its broad popularity and continued development. Altium Designer's Mixed Simulation (MixedSim) technology uses an improved core based on SPICE algorithms and is designed to simulate analog, digital or mixed analog-to-digital device electrical circuits. It is a true mixed-signal simulator, meaning that it can analyze circuits that include both analog and digital devices. It is fully SPICE3f5 compatible, as well as providing support for a range of PSpice ® and LTspice ® device models.
To learn more about which SPICE models are supported by the simulation engine in Altium Designer, refer to the [Supported Spice model Knowledge Base article](https://www.altium.com/documentation/knowledge-base/altium-designer/understand-spice-models-supported-in-altium) .
To access Mixed Simulation capabilities in Altium Designer, the **Mixed Simulation** system extension must be installed. This extension is installed with Altium Designer by default. It can be installed or removed manually.
For more information about managing extensions, refer to the *Extending Your Installation* page ( [Altium Designer Develop](/documentation/altium-designer/installation-management/extending-develop) , [Altium Designer Agile](/documentation/altium-designer/installation-management/extending-agile) , [Altium Designer](/documentation/altium-designer/installation-management/extending) ).
For a quick start with simulation in Altium Designer, you can find a set of simulation examples in the Shared Documents folder ( `C:\Users\Public\Documents\Altium\AD<Solution/Version>\Examples\Simulation Quick Start` for default installation). Each example demonstrates a real-world use case of simulation, complete with information on setting up the simulator and interpreting the results.
Altium Designer can import schematics in various formats, including OrCAD ® , LTspice and KiCad ® . These are imported using the *Import Wizard* , with each file type being handled by an extension installed in Altium Designer. Learn more about [Interfacing with Other Design Tools](/documentation/altium-designer/design-tools-interfacing) .
The simulation process in Altium Designer can be split into the following stages:
Verifying & Preparing a Project for Simulation – the design to be simulated should be verified and adequately prepared so you can receive the proper simulation results. This includes placing components with simulations models, setting signal sources and defining points of interest in the circuit using probes. The verification process gives feedback if something is wrong with the schematic to be analyzed.
Configuring & Running a Simulation – simulations are performed directly from the schematic and can also be re-run as you analyze the simulation waveforms. Quickly configure the required analysis type and the output expressions to be plotted, then run the simulation.
Working with Simulation Results – simulation results are displayed in the SimData editor. This is a feature-rich environment where you can quickly and efficiently analyze simulation results, enabling you to assess, debug and ultimately emerge confident in the operation of your design.
## Mixed Simulation – Example Guide
The collapsible section below takes you through the process of creating a simulation-ready schematic of a filter circuit, which is then used to run some circuit simulation analyses.
[![](../../reference-pics/Sim_ExGuide_AD24_2.webp?VersionId=PUkja.AVETKTU2l_gWoViXBHOYGFte_M)](../../reference-pics/Sim_ExGuide_AD24_2.webp?VersionId=PUkja.AVETKTU2l_gWoViXBHOYGFte_M)
**Creating a New Design Project**
1. Select the File » New » Project command from the main menus.
2. The *Create Project* dialog will open: A new project will be created, and the project entry will appear in the *Projects* panel. [![](../../reference-pics/Sim_ExGuide_CreateProject.webp?VersionId=UnOTlh8pSaRZRQUGdUqdLznachd1AKZy)](../../reference-pics/Sim_ExGuide_CreateProject.webp?VersionId=UnOTlh8pSaRZRQUGdUqdLznachd1AKZy)
  1. In the Locations list, select the entry for your Workspace (or the Local Projects entry if you are not using a Workspace).
  2. In the Project Type list, choose the <Empty> entry under the PCB type.
  3. Enter Filter in the Project Name field.
  4. Set other options on the right-hand side of the dialog as required (e.g., the storage folder) and click the Create button.
3. Right-click the project entry in the *Projects* panel and select the **Add New to Project » Schematic** command from the context menu. [![](../../reference-pics/Sim_ExGuide_AddSchematic.webp?VersionId=S.ybTQ9h2cUdQ.HkXtD6SQVcUYK_HIlS)](../../reference-pics/Sim_ExGuide_AddSchematic.webp?VersionId=S.ybTQ9h2cUdQ.HkXtD6SQVcUYK_HIlS)
4. A blank sheet of a new schematic document will appear. Save it on your hard drive by right-clicking its entry in the Projects panel and selecting the Save As command from the context menu. The Save As dialog will open, ready to save the document in the same location as the project file. Type Filter in the File name field and click Save (there is no need to type in the extension, as it will be added automatically).
5. Since you added a new document to the project, the project file has changed. Right-click on the project entry in the Projects panel, then select Save to save the project changes.
**Capturing the Circuit**
The filter circuit to be simulated is shown below. In this section, we will locate the required components, set up their component properties and then wire the schematic.
![Schematic of the filter circuit](../../reference-pics/Sim_ExGuide_CompletedSchematic_AD23.webp?VersionId=LFR0D4_.9X0DmyBbAKBdFiXPmgFjucr7)
Schematic of the filter circuit
### Placing Simulation-Ready Components
1. Components for the schematic will be sourced from the `Simulation Generic Components` library provided with an Altium Designer installation by default:
  1. Open the *Components* panel by clicking the **Panels** button at the bottom-right of the design space and selecting **Components** from the menu that appears. ![](../../reference-pics/Sim_ExGuide_Pnl_Components_Access.webp?VersionId=IxIMn6fTW1N445rFR7PpHuqmqhWvm1sM)
  2. Select the `Simulation Generic Components` library from the drop-down at the top of the panel (if the panel is in its compact mode) or from the **Categories** pane access by clicking the ![](../../reference-pics/Pnl_Components_Btn_Categories_AD23.webp) button at the top-left of the panel (if the panel is in its normal mode). The list of components the library provides will be presented in the panel. [![](../../reference-pics/Sim_ExGuide_Pnl_Components_SimulationGenericComponents.webp?VersionId=g5ynHUoxKDRcXWE9GeiUPVwik3odd8t4)](../../reference-pics/Sim_ExGuide_Pnl_Components_SimulationGenericComponents.webp?VersionId=g5ynHUoxKDRcXWE9GeiUPVwik3odd8t4)
2. Place the operational amplifier:
  1. In the component list, find the **OpAmp with power terminals** component, right-click its entry and select the **Place** command from the main menus. The component will appear attached to the cursor in the design space but do not place the component yet. [![](../../reference-pics/Sim_ExGuide_Pnl_Components_Place.webp?VersionId=j5qq95V0tQJM4DVsmshxKCznZiqE3y8S)](../../reference-pics/Sim_ExGuide_Pnl_Components_Place.webp?VersionId=j5qq95V0tQJM4DVsmshxKCznZiqE3y8S) You can use the *Component* panel's **Search** field to quickly find the component required.
  2. While the op amp is floating on the cursor, press the Tab key to open the Properties panel, where you can edit its properties before placing the component on the schematic.
  3. In the **General** region of the *Properties* panel, change the **Designator** to `U1` . ![](../../reference-pics/Sim_ExGuide_Pnl_Properties_SGC_OpAmp.webp?VersionId=OtQMdGMD6l_xjmfhAH.vyjNXy6rRFeRI)
  4. Click the Pause button ( ![](../../reference-pics/Btn_Pause-NoBG.webp) ) in the design space to return to component placement.
  5. Click in the design space to place an instance of the op amp.
  6. You will stay in component placement mode to place further component instances. Since only one instance of the op amp component is required for this circuit, right-click to exit component placement mode.
3. Place resistors:
  1. In the Components panel, find the Resistor component, right-click its entry and select the Place command from the main menus.
  2. While the resistor is floating on the cursor, press the Tab key.
  3. Change the component properties in the Properties panel that opens as follows: ![](../../reference-pics/Sim_ExGuide_Pnl_Properties_SimGenComponent_R1.webp?VersionId=NDo0ZkaKadtMsreOAil0Utp2YyB.6V9Z)
  4. Click the Pause button ( ![](../../reference-pics/Btn_Pause-NoBG.webp) ) in the design space to return to component placement.
  5. Click in the design space to place an instance of the resistor. ![](../../reference-pics/Sim_ExGuide_SimGenComponent_R1.webp?VersionId=bJcGs3NQ7KOWsNAasbY3HiBAvZ46wczo)
  6. Move the cursor and click in the design space to place another instance of the resistor with the same value. The designator of the new instance will be incremented automatically ( `R2` ). ![](../../reference-pics/Sim_ExGuide_SimGenComponent_R2.webp?VersionId=twNuIURwWKv5w.iYzj6nmjLaXqJ162HK)
  7. Right-click to exit component placement mode.
4. Place capacitors:
  1. In the Components panel, find the Capacitor component, right-click its entry and select the Place command from the main menus.
  2. While the capacitor is floating on the cursor, press the Tab key.
  3. Change the component properties in the Properties panel that opens as follows: ![](../../reference-pics/Sim_ExGuide_Pnl_Properties_SimGenComponent_C1_AD23.webp?VersionId=h0xani8IpALZKUck1mja0w2LFEYZmwRh)
  4. Click the Pause button ( ![](../../reference-pics/Btn_Pause-NoBG.webp) ) in the design space to return to component placement.
  5. Click in the design space to place an instance of the capacitor. ![](../../reference-pics/Sim_ExGuide_SimGenComponent_C1.webp?VersionId=JYo1NqqWU1GGizR2v2n5Z3Zd_ZjapOfM)
  6. While the capacitor is still floating on the cursor, ready to place another instance of the capacitor, press the Tab key.
  7. In the Parameters region of the Properties panel, change the Value of the Value parameter to 56p .
  8. Click the Pause button ( ![](../../reference-pics/Btn_Pause-NoBG.webp) ) in the design space to return to component placement.
  9. Press the Spacebar to rotate the component in 90° increments until it has the correct orientation.
  10. Move the cursor and click in the design space to place another instance of the capacitor. The designator of the new instance will be incremented automatically ( `C2` ). ![](../../reference-pics/Sim_ExGuide_SimGenComponent_C2.webp?VersionId=GxjS7gb3yol7k.O6cgK4Vz7qrMljDtrK)
  11. Right-click to exit component placement mode.
### Adding the Voltage Sources
To power the circuit when simulating, voltage sources are needed.
1. Place the VDD voltage source:
  1. Select the Simulate » Place Sources » Voltage Source command from the main menus.
  2. While the voltage source is floating on the cursor, press the Tab key.
  3. Change the source properties in the Properties panel that opens as follows: ![](../../reference-pics/Sim_ExGuide_Pnl_Properties_VoltageSource_VDD_AD23.webp?VersionId=VWsgHfYEShVvHBsSgrRPS9xFnzrpQ9ux)
  4. Click the Pause button ( ![](../../reference-pics/Btn_Pause-NoBG.webp) ) in the design space to return to voltage source placement.
  5. Click in the design space to place an instance of the voltage source. ![](../../reference-pics/Sim_ExGuide_NetLabel_VoltageSource_VDD.webp?VersionId=SnC3TbJNxbqoxudmyvvP4enlzZmVHoiZ)
2. Place the VSS voltage source:
  1. While the voltage source is still floating on the cursor, ready to place another instance of the source, press the Tab key.
  2. Change the source properties in the Properties panel that opens as follows: ![](../../reference-pics/Sim_ExGuide_Pnl_Properties_VoltageSource_VSS_AD23.webp?VersionId=ybFy4wkckYf38kg9SdUY9or6IHyCQ5vk)
  3. Click the Pause button ( ![](../../reference-pics/Btn_Pause-NoBG.webp) ) in the design space to return to voltage source placement.
  4. Move the cursor and click in the design space to place another instance of the voltage source. ![](../../reference-pics/Sim_ExGuide_NetLabel_VoltageSource_VSS.webp?VersionId=5eMJqCnIP3y7OJdgnVz1aArnvkHjtSnN)
3. Place the sinusoidal voltage source:
  1. While the voltage source is still floating on the cursor, ready to place another instance of the source, press the Tab key.
  2. Change the source properties in the Properties panel that opens as follows: ![](../../reference-pics/Sim_ExGuide_Pnl_Properties_VoltageSource_VIN_AD23.webp?VersionId=kqw2o9rjhnY7xfSP3k_SePDPLm..Zp5g)
  3. Click the Pause button ( ![](../../reference-pics/Btn_Pause-NoBG.webp) ) in the design space to return to voltage source placement.
  4. Move the cursor and click in the design space to place another instance of the voltage source. ![](../../reference-pics/Sim_ExGuide_NetLabel_VoltageSource_VIN.webp?VersionId=H0rtPeg.0rhIZi34EIYHiBuPzOSB8Lr7)
  5. Right-click to exit component placement mode.
### Wiring Up the Circuit
Wiring is the process of creating connectivity between the various components of your circuit. In this section, the circuit will be wired up according to the image below.
![](../../reference-pics/Sim_ExGuide_SchematicWiringUp.webp?VersionId=lGNXfFxv69qB7s01nbkSNZARYL8V89K3)
1. Select the Place » Wire command from the main menus.
2. Position the cursor over the hotspot of the " + " pin of the op amp – a red connection marker (red cross) will appear at the cursor location. This indicates that the cursor is over a valid electrical connection point on the component.
3. Click to anchor the starting point for the wire.
4. Position the cursor over the hotspot of the nearest pin of R2 until you see the cursor change to a red connection marker.
5. Click to connect the wire to the pin. The cursor will release from that wire.
6. Wire up the rest of your circuit, as shown in the video below.
7. When you have finished placing all the wires, right-click to exit placement mode.
Click in the design space to anchor a series of vertex points that define the shape of the wire.
If the wire is forming a corner in the wrong direction, press Spacebar to toggle the corner direction.
### Adding Power Ports
1. Place GND power ports:
  1. Select the Place » Power Port command from the main menus.
  2. While the power port is floating on the cursor, press the Tab key.
  3. In the **Properties** region of the *Properties* panel, set **Name** = `GND` and **Style** = **Power Ground** . ![](../../reference-pics/Sim_ExGuide_Pnl_Properties_PowerPort_GND.webp?VersionId=Vc.BK4RmXuBkVCrj12V2hutGsMnbEwZ8)
  4. Click the Pause button ( ![](../../reference-pics/Btn_Pause-NoBG.webp) ) in the design space to return to power port placement.
  5. Place three power ports, one on each of the " **-** " pins of the voltage source components, as shown in the image below. If required, rotate the floating power port by pressing the **Spacebar** . ![](../../reference-pics/Sim_ExGuide_PowerPort_GND.webp?VersionId=OVy_wdp26YxpkqsYPMJHgQufOQhB7xY8)
2. Place VDD power ports:
  1. While the power port is floating on the cursor, press the Tab key and set Name = VDD and Style = Bar in the Properties panel.
  2. Click the Pause button ( ![](../../reference-pics/Btn_Pause-NoBG.webp) ) in the design space to return to power port placement.
  3. Place two power ports, as shown in the image below. ![](../../reference-pics/Sim_ExGuide_PowerPort_VDD_AD23.webp?VersionId=aiY1j02ePCFe98a1agk1pR3VLYEyQMqI)
3. Place VSS power ports:
  1. While the power port is floating on the cursor, press the Tab key and set Name = VSS and Style = Bar in the Properties panel.
  2. Click the Pause button ( ![](../../reference-pics/Btn_Pause-NoBG.webp) ) in the design space to return to power port placement.
  3. Place three power ports, as shown in the image below. ![](../../reference-pics/Sim_ExGuide_PowerPort_VSS_AD23.webp?VersionId=AnlsYZzrIPipLPoQT5gzt5gXCAGiN2G5)
  4. Right-click to exit placement mode.
### Adding Net Labels
1. Place a net label for the input net:
  1. Select the Place » Net Label command from the main menus.
  2. While the power port is floating on the cursor, press the **Tab** key and set **Net Name** = `IN` . ![](../../reference-pics/Sim_ExGuide_Pnl_Properties_NetLabel_In.webp?VersionId=_BeRtZ65EtZZj_8QiRcmWSazw.EO3Ib4)
  3. Click the Pause button ( ![](../../reference-pics/Btn_Pause-NoBG.webp) ) in the design space to return to net label placement.
  4. Click to place the net label on the wire between `VIN` and `R1` . Note that the bottom left corner of the net label is its hotspot – this point must touch the wire. ![](../../reference-pics/Sim_ExGuide_NetLabel_In_AD23.webp?VersionId=QqL.Dn3i6dynbu.0ZucTrz4fWZKRP2mt)
2. Place a net label for the output net:
  1. While the power port is floating on the cursor, press the Tab key and set Net Name = OUT .
  2. Click to place the net label on the wire exiting the output pin of the op amp. ![](../../reference-pics/Sim_ExGuide_NetLabel_Out_AD23.webp?VersionId=Et_A1w1egAI6qVRCCOo0tyfsV5vfwb8f)
  3. Right-click to exit placement mode.
3. Save the schematic document by right-clicking its entry in the Projects panel and selecting Save from the context menu.
**Preparing the Project for Simulation**
Altium Designer allows you to run circuit simulations directly from the schematic. The simulations are configured and driven from the *Simulation Dashboard* panel.
1. Open the Simulation Dashboard panel by clicking the Panels button at the bottom-right of the design space and selecting Simulation Dashboard from the menu that appears.
2. Expand the **Verification** collapsible region of the panel and click the **Start Verification** button. A green check should appear for both **Electrical Rule Check** and **Simulation Models** entries in the region. [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_Verification.webp?VersionId=GOVz9TMSmeV.Voeo_ssVqhYBx8CgX57_)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_Verification.webp?VersionId=GOVz9TMSmeV.Voeo_ssVqhYBx8CgX57_)
3. If any violations are detected, find and fix violation conditions to continue.
4. Expand the **Preparation** collapsible region of the panel and make sure that all three voltage sources added to the schematic are shown in the **Simulation Sources** list and enabled. [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_Preparation.webp?VersionId=h04C4PJsOWBChBaKRaTxO0qDWSQ_yNqi)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_Preparation.webp?VersionId=h04C4PJsOWBChBaKRaTxO0qDWSQ_yNqi)
Refer to the
Verifying & Preparing a Project for Simulation
page to learn more.
**Configuring the Analyses**
### Setting Up a Transient Analysis
A transient analysis generates output like that normally shown on an oscilloscope, computing the transient output variables (voltage, current, or power) as a function of time over the user-specified time interval.
1. Expand the **Analysis Setup & Run** collapsible region of the *Simulation Dashboard* panel and the **Transient** region therein. [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_Expanded_AD24_0.webp?VersionId=w889OkkhMq92vL41U.YbX2a1QNndIdK0)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_Expanded_AD24_0.webp?VersionId=w889OkkhMq92vL41U.YbX2a1QNndIdK0)
2. Make sure that the Interval option is selected ( ![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_Mode.webp?VersionId=jW9EhuH4GV4d7KcQ6uIXEf0KspzSUHq_) ) and enter the following values: [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_Settings_AD24_0.webp?VersionId=lZFQlCfOe5TOlaBWZzn3ByquSHGr6Iof)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_Settings_AD24_0.webp?VersionId=lZFQlCfOe5TOlaBWZzn3ByquSHGr6Iof)
  From = 0
  To = 60u
  Step = 100n
3. Add a new expression for the input signal. This expression will be outputted as a waveform in the simulation result document:
  1. Click the **Add** control under the **Output Expressions** header to add a field for a new expression to be outputted as a waveform in the simulation result document. [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_AddOutputExpression_AD24_0.webp?VersionId=VKyc7tqKVujsxkcqLHaqj5qlu6imjWsC)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_AddOutputExpression_AD24_0.webp?VersionId=VKyc7tqKVujsxkcqLHaqj5qlu6imjWsC)
  2. Click the ![](../../reference-pics/Pnl_SimulationDashboard_ConfigureOutputExpression_AD23.webp?VersionId=hshQZCRXpVGZva4jKr6ADp1_bpyzqVib) button at the right of the added field to access the *Add Output Expression* dialog, where the output expression can be configured. [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_EditOutputExpression_AD24_0.webp?VersionId=qxit98jAmNjzF1KiMvCk9zywm.BZDPQJ)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_EditOutputExpression_AD24_0.webp?VersionId=qxit98jAmNjzF1KiMvCk9zywm.BZDPQJ)
  3. In the Add Output Expression dialog, select Node Voltages from the drop-down in the Waveform region and click the v(IN) entry in the list below. The v(IN) expression will be added to the Expression Y field of the dialog.
  4. Click **Create** in the *Add Output Expression* dialog. The expression will appear in the *Simulation Dashboard* panel. [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_CreateOutputExpression_AD24_0.webp?VersionId=HMroEepoCB2y7NxpjNlUtsM7VGmwtytf)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_CreateOutputExpression_AD24_0.webp?VersionId=HMroEepoCB2y7NxpjNlUtsM7VGmwtytf)
4. Add an output expression for the output signal:
  1. Click the Add control in the Simulation Dashboard panel to add a field for another output expression and then the button at the right of the added field.
  2. In the Add Output Expression dialog, select Node Voltages from the drop-down in the Waveform region and click the v(OUT) entry in the list below.
  3. Select **New Plot** in the **Plot Number** drop-down to draw the waveform for this expression in another plot in the simulation result document. After selecting, the drop-down will show **2** . [![](../../reference-pics/Sim_ExGuide_Dlg_AddOutputExpression_VOUT.webp?VersionId=ZsUoW7oGgBLxQJ5D09wzMff0ILPmqio2)](../../reference-pics/Sim_ExGuide_Dlg_AddOutputExpression_VOUT.webp?VersionId=ZsUoW7oGgBLxQJ5D09wzMff0ILPmqio2)
  4. Click Create in the Add Output Expression dialog to add the expression to the Simulation Dashboard panel.
5. At this point, the transient analysis is configured. Its options should look in the *Simulation Dashboard* panel as shown below. [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_Configured_AD24_0.webp?VersionId=Nk9RrMdn1FMuvPB_5bRkJuY7FEyDhGWu)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_Configured_AD24_0.webp?VersionId=Nk9RrMdn1FMuvPB_5bRkJuY7FEyDhGWu)
### Setting Up an AC Sweep Analysis
An AC sweep analysis generates output that shows the frequency response of the circuit, calculating the small-signal AC output variables as a function of frequency. The desired output of an AC small-signal analysis is usually a transfer function, e.g., voltage gain.
1. In the Simulation Dashboard panel, expand the AC Sweep region within the Analysis Setup & Run collapsible region.
2. Select Decade as the sweep Type and enter the following values: [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_ACSweep_Settings_AD24_2.webp?VersionId=fSqS4luU_QAiSP6lGWM4rmu9VhVpQa5t)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_ACSweep_Settings_AD24_2.webp?VersionId=fSqS4luU_QAiSP6lGWM4rmu9VhVpQa5t)
  Start Frequency = 100m
  End Frequency = 1meg
  Points/Dec = 100
3. Add an output expression for the magnitude in decibels of the input signal: [![](../../reference-pics/Sim_ExGuide_Dlg_AddOutputExpression_ACSweep_VIN_Magnitude.webp?VersionId=0bpg4nFdz83w3pKgNj87qaei2ACwt7_E)](../../reference-pics/Sim_ExGuide_Dlg_AddOutputExpression_ACSweep_VIN_Magnitude.webp?VersionId=0bpg4nFdz83w3pKgNj87qaei2ACwt7_E)
  1. Click the Add control under the Output Expressions header to add a field for a new expression and then the button at the right of the added field.
  2. In the Add Output Expression dialog, select Node Voltages from the drop-down in the Waveform region and click the v(IN) entry in the list below.
  3. Select Magnitude (dB) from the Complex Functions drop-down in the Add Output Expression dialog and click Create .
4. Add an output expression for the magnitude in decibels of the output signal:
  1. Click the Add control under the Output Expressions header to add a field for a new expression and then the button at the right of the added field.
  2. In the Add Output Expression dialog, select Node Voltages from the drop-down in the Waveform region and click the v(OUT) entry in the list below.
  3. Select Magnitude (dB) from the Complex Functions drop-down in the Add Output Expression dialog and click Create .
5. Add an output expression for the phase in degrees of the input signal: [![](../../reference-pics/Sim_ExGuide_Dlg_AddOutputExpression_ACSweep_VIN_Phase.webp?VersionId=S96ZVjY29bQ1WzoVEpeP_R4HtFriIXwf)](../../reference-pics/Sim_ExGuide_Dlg_AddOutputExpression_ACSweep_VIN_Phase.webp?VersionId=S96ZVjY29bQ1WzoVEpeP_R4HtFriIXwf)
  1. Click the Add control in the Simulation Dashboard panel to add a field for another output expression and the button at the right of the added field.
  2. In the Add Output Expression dialog, select Node Voltages from the drop-down in the Waveform region and click the v(IN) entry in the list below.
  3. Select Phase (Deg) from the Complex Functions drop-down in the Add Output Expression dialog.
  4. Select New Plot in the Plot Number drop-down and then click Create in the Add Output Expression dialog.
6. Add an output expression for the phase in degrees of the output signal:
  1. Click the Add control in the Simulation Dashboard panel to add a field for another output expression and the button at the right of the added field.
  2. In the Add Output Expression dialog, select Node Voltages from the drop-down in the Waveform region and click the v(OUT) entry in the list below.
  3. Select Phase (Deg) from the Complex Functions drop-down in the Add Output Expression dialog.
7. At this point, the AC sweep analysis is configured. Its options should be in the *Simulation Dashboard* panel as shown below. [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_ACSweep_Configured_AD24_2.webp?VersionId=NINaABMEFcVkh.sV6qN4HucUiX.xm_rm)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_ACSweep_Configured_AD24_2.webp?VersionId=NINaABMEFcVkh.sV6qN4HucUiX.xm_rm)
8. The simulation configuration file ( `project_sim_config.simcfg` ) will appear in the `Settings\Simulation Documents` folder of the project structure in the *Projects* panel. Save the document by right-clicking its entry in the *Projects* panel and selecting the **Save As** command from the context menu. [![](../../reference-pics/Sim_ExGuide_Pnl_Projects_SimCfg_SaveAs.webp?VersionId=uO.Hh3.l9AYc8eodHSfyio4zZRS4cvlX)](../../reference-pics/Sim_ExGuide_Pnl_Projects_SimCfg_SaveAs.webp?VersionId=uO.Hh3.l9AYc8eodHSfyio4zZRS4cvlX) The *Save As* dialog will open, ready to save the document in the project folder on your hard drive. Click **Save** to save the document in this default location with the default name.
9. Save the project file by right-clicking its entry in the Projects panel and selecting the Save command from the context menu.
Refer to the
Configuring & Running a Simulation
page to learn more.
**Running the Analyses and Exploring the Results**
1. Click the **Run** button at the right of the **Transient** region header in the *Simulation Dashboard* panel to perform the transient analysis. [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_Run_AD23.webp?VersionId=eW.Pg3C5SG2CliHd8JLHCY7ajGCYr5gq)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_Transient_Run_AD23.webp?VersionId=eW.Pg3C5SG2CliHd8JLHCY7ajGCYr5gq)
2. When the simulation succeeds, the Messages panel will report about successfully completed simulation. It can be closed.
3. A new simulation result document named `Filter.sdf` will automatically open in the SimData editor as a document tab. It contains a single **Transient Analysis** chart (indicated by a tab at the bottom of the document), with two plots, each containing a single waveform, `v(IN)` and `v(OUT)` , respectively. [![](../../reference-pics/Sim_ExGuide_SDF_Transient_Structure.webp?VersionId=V_yryq9uAVQf_VSuaabJk2GUa1hb13y.)](../../reference-pics/Sim_ExGuide_SDF_Transient_Structure.webp?VersionId=V_yryq9uAVQf_VSuaabJk2GUa1hb13y.)
4. Switch to the schematic document by clicking its tab at the top of the design space.
5. Click the **Run** button at the right of the **AC Sweep** region header in the *Simulation Dashboard* panel to perform the AC sweep analysis. [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_ACSweep_Run_AD23.webp?VersionId=j9TAW85.4jriY0_AilDUcITFy0n4QKQ4)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_AnalysisSetupRun_ACSweep_Run_AD23.webp?VersionId=j9TAW85.4jriY0_AilDUcITFy0n4QKQ4)
6. Close the Messages panel.
7. The simulation result document containing a single **AC Analysis** chart will open. The chart includes two plots, with two waveforms in each. [![](../../reference-pics/Sim_ExGuide_SDF_ACSweep.webp?VersionId=fVHfCEm2vwd8JEufQMF5lU08kqmlXkxR)](../../reference-pics/Sim_ExGuide_SDF_ACSweep.webp?VersionId=fVHfCEm2vwd8JEufQMF5lU08kqmlXkxR)
8. Determine the 3dB point using the measurement cursors:
  1. Right-click on the dB(v(OUT)) wave and select Cursor A .
  2. Position cursor A in the lowpass section by dragging the marker (the location is not critical, as long as it is in the lowpass region). [![](../../reference-pics/Sim_ExGuide_SDF_ACSweep_AddCursorA_AD23.webp?VersionId=boroFtX_FrUo7lWI5i_t9giBa0Rb7ux9)](../../reference-pics/Sim_ExGuide_SDF_ACSweep_AddCursorA_AD23.webp?VersionId=boroFtX_FrUo7lWI5i_t9giBa0Rb7ux9)
  3. Right-click on the dB(v(OUT)) wave again and select Cursor B .
  4. The Sim Data panel will be used to help locate the cursor (if the panel is not visible, click the Panels button at the bottom-right of the design space and select Sim Data from the menu that appears to display it).
  5. While watching the B-A Measurement value in the Measurement Cursors region of the Sim Data panel, click and drag Cursor B to give a Y (gain) value of -3.
  6. It can be seen that the X result for **Wave Name** B is appr. 20k, indicating that the 3dB point of the filter circuit is 20kHz. [![](../../reference-pics/Sim_ExGuide_SDF_ACSweep_Measurements.webp?VersionId=oi_I_063OQDIijYwi2RfDRHJsAsfdH5C)](../../reference-pics/Sim_ExGuide_SDF_ACSweep_Measurements.webp?VersionId=oi_I_063OQDIijYwi2RfDRHJsAsfdH5C)
  7. To clear the cursors, right-click on each cursor marker and select Cursor Off .
  8. To clear filtering in the document, click the Clear button at the bottom-right of the design space.
9. The simulation result document ( `Filter.sdf` ) will appear in the `Generated\Simulation Documents` folder of the project structure in the *Projects* panel. Save the document by right-clicking its entry in the *Projects* panel and selecting the **Save As** command from the context menu. [![](../../reference-pics/Sim_ExGuide_Pnl_Projects_SDF_SaveAs.webp?VersionId=6MrZTj9ebNNVwGQSnFUryUvaGnjd0WFA)](../../reference-pics/Sim_ExGuide_Pnl_Projects_SDF_SaveAs.webp?VersionId=6MrZTj9ebNNVwGQSnFUryUvaGnjd0WFA) The *Save As* dialog will open, ready to save the document in the `Simulation` subfolder of the project folder on your hard drive. Click **Save** to save the document in this default location with the default name.
10. Switch to the schematic document by clicking its tab at the top of the design space.
11. In the *Simulation Dashboard* panel, expand the **Results** collapsible region. The region will contain the list of performed simulation runs ( **Transient Analysis** and **AC Analysis** in this example). [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_Results.webp?VersionId=cDVzh.pA4K0W6cC.QHwOhabRpwsMaSnB)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_Results.webp?VersionId=cDVzh.pA4K0W6cC.QHwOhabRpwsMaSnB)
12. To show the results of the transient analysis run previously, click the ![](../../reference-pics/Pnl_SimulationDashboard_Results_DotDotDot_AD23.webp?VersionId=nz2gt25V.U0nkJiIiQKQ9BGQMGRX3.iG) button at the right of the **Transient Analysis** entry and select **Show Results** . [![](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_Results_ShowResults_AD23.webp?VersionId=1GkmRRc8B7JbyT3D.0V4nGxJpkB33w_a)](../../reference-pics/Sim_ExGuide_Pnl_SimulationDashboard_Results_ShowResults_AD23.webp?VersionId=1GkmRRc8B7JbyT3D.0V4nGxJpkB33w_a) The simulation result document will open to show the results of the transient analysis.
13. Save modified project documents and the project itself by right-clicking their entries in the Projects panel and selecting the Save command from the context menu.
14. If you created the project in your connected Workspace, right-click the project entry in the Projects panel and select the Save to Server command from the context menu and then click OK in the Save to Server dialog that opens.
Refer to the [Working with Simulation Results](/documentation/altium-designer/circuit-simulation/results) page to learn more.
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.