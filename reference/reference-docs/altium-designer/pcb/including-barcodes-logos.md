# Including Barcodes & Logos

_Source: https://www.altium.com/documentation/altium-designer/pcb/including-barcodes-logos_

Your Altium Designer's PCB editor provides the ability to place barcode symbols directly onto any layer of a PCB, allowing barcodes to be easily imprinted on a PCB as part of the manufacturing process. In addition, the editor supports several methods for adding graphical images to a PCB design document, which is great for getting your company logo on board!
## Adding a Barcode
Altium Designer allows barcode symbols to be placed directly onto a PCB on any layer, allowing barcodes to be easily imprinted on a PCB as part of the manufacturing process. Barcodes are commonly used to tag and identify PCBs, streamlining inventory tracking, for example, through the use of automated scan machines. Different types of barcodes are supported: linear barcodes, QR codes, and data matrix codes. Special strings are also supported. A barcode is placed within a PCB document as a configured [Text object](/documentation/altium-designer/pcb/text-objects) ( **Place » String** or **Place » Text Frame** ). To generate a barcode of the required type, access the properties of the text object through the [Properties panel](/documentation/altium-designer/pcb/text-objects#text_properties) , set **Font Type** to **BarCode** in the **Properties** region, then set **Type** to **Linear** , **QR Code** , or **Data Matrix** .
Support for QR codes and data matrix codes is available when the `PCB.QRCodes` option is enabled in the [Advanced Settings dialog](/documentation/altium-designer/preferences/system#Advanced_Settings_Dlg) .
### Configuring a Linear Barcode
After configuring a text object as a linear barcode (by setting its **Font Type** to **BarCode** and selecting **Linear** as its **Type** ), define the display options as required in the object's *Properties* panel. BarCode ISO **Code 39** (US Department of Defense standard) and **Code 128** (global trade identification standard) are supported, and the actual text string from which the barcode is derived can also be displayed by enabling the **Show Text** option.
When showing text, choose a TrueType font and set the height for the text accordingly.
[![Example barcode with original (human-readable) text beneath.](../../../reference-pics/Barcode_Example_AD24_9.webp?VersionId=OJ3ZtvZdBtoy0jsWQ77hC8T.ybaI5j72)](../../../reference-pics/Barcode_Example_AD24_9.webp?VersionId=OJ3ZtvZdBtoy0jsWQ77hC8T.ybaI5j72)
Example barcode with original (human-readable) text beneath.
Specify the height and width of the barcode using either a desired overall width or a minimum barcode element width to control sizing. Whichever method is used, be sure to use sizing that will render the barcode readable to the appropriate scanners!
By using a combination of barcode and inverted text strings, along with fills if necessary, a nice barcode area can be defined on a board, with more information textually than would otherwise be afforded by just the originating barcode text, as shown below.
[![Example using inverted barcode and additional inverted text strings.](../../../reference-pics/Barcode_AdditionalInvertedStrings.webp?VersionId=eLK6h51e0tang6EaPde1ymaaDzQhViN3)](../../../reference-pics/Barcode_AdditionalInvertedStrings.webp?VersionId=eLK6h51e0tang6EaPde1ymaaDzQhViN3)
Example using inverted barcode and additional inverted text strings.
### Configuring a QR Code or Data Matrix
A QR code is a 2D barcode that can be digitally read by smartphones and contains information just like barcodes. They can be used to make a call, send a message or email, or even open a website. A data matrix is a two-dimensional code arranged in either a square or rectangular pattern.
After configuring a text object as a QR code or data matrix (by setting its **Font Type** to **BarCode** and selecting **QR Code** or **Data Matrix** , respectively, as its **Type** ), define the display options as required in the object's *Properties* panel. Select the required **Size Mode** and use the options to specify the dimensions of the code:
**By Pixel Width** – enter the width of a single pixel of the QR code / data matrix in the **Pixel Width** filed. This option helps ensure the image can be reproduced.
**By Full Width** – enter the overall width of the QR code / data matrix in the **Full Width** field.
Enter the size of the margin on the left and right edges in the **Horizontal Margin** field and the size of the margin on the top and bottom edges in the **Vertical Margin** field. Configure the text in the design space by using the **Font Name** drop-down and the **Show Text** option (enable or disable). When the **Inverted** option is enabled, the QR code / data matrix is inverted, and a border is added on all four sides.
| ❯ ❮ 1 Javascript ID: Barcodes_Examples_AD24_9 |
|---|
| Example QR code with original (human-readable) text beneath. Example data matrix with original (human-readable) text beneath. |
## Adding a Graphic
Typically, when fabricating a board, the owner company - the company that designed the board and hopes to make a tidy profit from its commercial availability and success - will want to 'stamp' its ownership. Sure, this can be achieved through simple text on the silkscreen layer, but more often than not, the company's logo is a far more eye-catching and effective alternative. Catering for this requirement, the software's PCB Editor supports several methods for adding graphical images to a PCB design document.
### Placing a Graphic as a Font
It is possible to create a custom TrueType font that contains a graphic as a glyph (one of the characters in the font) and then place a string on the PCB board that uses that font. In addition to the ease of use, another great advantage of this method is that if the font glyphs are created from vector graphic images, they can be accurately scaled.
A font of many standard symbols used in PCB design – including: lead free, recycle, static sensitive, Earth, C-Tick, UL, CE, FCC, and many others – has been created by one of the leading experts in designing with Altium Design Software – Darren Moore from Mooretronics. Check the [related forum thread](https://forum.live.altium.com/#posts/61899) from which the font is available for download.
The font is licensed as Cardware, refer to the `Readme.txt` included in the downloaded ZIP for conditions of use. The readme also includes a list of the available graphics. Note that many are available with text or without text, the preferred version is chosen by using the upper or lower case letter. The image below shows a sample of the graphics available in the font.
[![A sample of some of the useful graphics in the Mooretronics font.](../../../reference-pics/Mooretronics_Font.webp?VersionId=Lf.wVwT4v0J3hwmkQJSCgm8Xx_r9DcP3)](../../../reference-pics/Mooretronics_Font.webp?VersionId=Lf.wVwT4v0J3hwmkQJSCgm8Xx_r9DcP3) A sample of some of the useful graphics in the Mooretronics font.
### Placing a Graphic on the PCB
To place a JPG, BMP, PNG, or SVG format graphic on the PCB, select the **Place » Graphics** command.
After launching the command, you will be prompted to provide two clicks to define a rectangular area for the image to be placed in. You will then be prompted to select the graphic file . Once it has been selected, the *Import Image* dialog will open. Configure the image settings as required and click **OK** to create the graphic on the active PCB layer.
**Options and Controls of the Import Image Dialog**
Inverted Levels - use to invert the colors of the image. The preview image updates accordingly.
Composing - select Union to allow the graphic to be moved or resized as a single object.
Quality - select the desired DPI setting from the drop-down.
Notes:
The image will be imported and scaled to fit in the largest available vertical or horizontal distance within the rectangular area you defined, maintaining its original aspect ratio.
If the graphic is placed as a Union then it can be moved ( click and drag ) or resized ( right-click » Unions » Resize Union ) as a single object.
### Pasting a Metafile Directly from the Windows Clipboard
For a logo, the PCB editor also supports pasting a metafile directly from the Windows clipboard onto the current PCB layer using the standard Windows **Ctrl+V** paste command. Supported metafile data includes bitmaps, lines, arcs, simple fills, and true type text - allowing you to easily paste logos and other graphical symbols.
Note that not all image editors place the image data into the clipboard as metafile data. One approach to ensure this happens is to first paste the image into Microsoft Word, then copy it from there and paste it into your Altium Designer software. To do this:
1. Paste or insert the desired logo image (in BMP or PNG format) into a Microsoft Word document. It is recommended to either copy/paste the image from an image editor into Word or use Word's Insert » Picture command, as Word treats an image that is dragged and dropped into an open Word file differently from an image that is pasted or inserted.
2. Highlight the image in Microsoft Word and copy it to the clipboard.
3. Open the required target PCB document in Altium Designer.
4. Paste the image from the clipboard ( Edit » Paste or Ctrl+V ).
5. The image will appear floating on the cursor. Click at the desired location in the workspace to effect placement.
Black pixels in the original image are mapped to regions, and any color other than black is mapped to a void.
Pixels are converted to regions, and unions of contiguous adjoining regions are made.
Imported data will be put onto the current layer, adopting the color you have chosen for that layer. The PCB objects created during the paste process are automatically added to a Union. After pasting, the Union's editing handles can be used to fine-tune the size of the pasted image. Unions resulting from a paste can also be resized at any time using the **Resize Union** command from the right-mouse menu (click to select the required union after launching the **Resize Union** command).
The
Paste from other applications
option on the
PCB Editor - General page
of the
Preferences
dialog is used to set the
Preferred Format
to
Metafile
or
Text
. For a graphic, this option has no impact - each independent shape in the graphic is converted to a region object. When pasting a text string, each character is converted to a text string if the option is set to
Metafile
, whereas the entire string is pasted as an Altium Design Software string if the option is set to
Text
.
[![The Altium logo is pasted as a graphic; each letter in the graphic is converted into a region object.](../../../reference-pics/PasteGraphic.webp?VersionId=8FBHz5LwvGQOVpP_Aqtu8iy1jdJDWsHs)](../../../reference-pics/PasteGraphic.webp?VersionId=8FBHz5LwvGQOVpP_Aqtu8iy1jdJDWsHs) The Altium logo is pasted as a graphic; each letter in the graphic is converted into a region object.
### Placing as an OLE Object
A graphic stored in BMP format can also be placed as an OLE object onto the active PCB document. This is made possible through **Object Linking and Embedding** (OLE) technology in the PCB Editor.
The graphic must be in
*.bmp
format.
First, make the layer on which you wish to place the OLE Object data the active layer in the workspace. After launching the command ( **Place » Object From File** ), the standard Windows *Choose file* dialog will appear. Use this dialog to browse the required BMP image file. After clicking **Open** , the data from the chosen file will appear floating on the cursor. Position as required within the workspace and click or press **Enter** to effect placement.
![A BMP image is placed as an OLE object onto a PCB document.](../../../reference-pics/bar_code_static.webp?VersionId=HE9sOGPn5vdOsvRqaSReN4PMW5L9QKps) A BMP image is placed as an OLE object onto a PCB document.
Script below. hic sunt dracones --
Printer-friendly version
If you find an issue, select the text/image and press
Ctrl + Enter
to send us your feedback.