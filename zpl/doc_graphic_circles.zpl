^XA

^FX Test ^GC (Graphic Circle) command with various parameters
^CF0,30
^FO50,50^FDGraphic Circles Test^FS

^FX Small circle (diameter 50, thickness 3)
^FO100,100^GC50,3^FS
^FO130,155^FDA^FS

^FX Medium circle (diameter 100, thickness 5)
^FO200,100^GC100,5^FS
^FO240,205^FDB^FS

^FX Large circle (diameter 150, thickness 10)
^FO350,100^GC150,10^FS
^FO410,280^FDC^FS

^FX Filled circle (diameter 80, thickness 80)
^FO550,100^GC80,80^FS
^FO570,185^FDD^FS

^FX Overlapping circles
^FO100,350^GC100,3^FS
^FO150,350^GC100,3^FS
^FO125,385^FDOverlap^FS

^XZ
