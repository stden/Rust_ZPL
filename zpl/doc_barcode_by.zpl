^XA

^FX Test ^BY (Barcode Field Default) command
^CF0,30
^FO50,50^FDBarcode Width Tests^FS

^FX Module width 2, bar width ratio 3.0, height 100
^BY2,3.0,100
^FO50,100^BC^FD123456^FS
^FO50,220^FDWidth: 2^FS

^FX Module width 3, bar width ratio 3.0, height 100
^BY3,3.0,100
^FO250,100^BC^FD123456^FS
^FO250,220^FDWidth: 3^FS

^FX Module width 5, bar width ratio 2.5, height 120
^BY5,2.5,120
^FO450,100^BC^FD123456^FS
^FO450,250^FDWidth: 5^FS

^FX Different bar codes with various widths
^BY2,2,80
^FO50,350^BC^FDABC123^FS

^BY4,2,80
^FO50,500^BC^FDABC123^FS

^BY6,2,80
^FO50,650^BC^FDABC123^FS

^XZ
