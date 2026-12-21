# Third-Party Notices

This project includes or depends on the following third-party open-source software:

---

## 1. Surface Plotter (`net.ericaro.surfaceplotter`)

- **Origin**: Originally written by Yanto Suryono (1996–2001) and adapted for Swing by Eric Aro (`net.ericaro:surfaceplotter:2.0.1`, https://github.com/ericaro/surfaceplotter).
- **Location in Repository**:
  - `src/main/java/net/ericaro/surfaceplotter/` (excluding `point/Point3D.java` and `point/PointKDTree.java`)
  - `src/main/resources/net/ericaro/surfaceplotter/`
- **Modifications**:
  - `JSurface.java` has been extended to support plotting `Point3D` overlays indexed by `PointKDTree`, plus Java 21+ compatibility and bug fixes.
  - `JSurfacePanel.java` and `JGridBagScrollPane.java` have minor deprecation fixes for modern Java compatibility.
- **License**: GNU Lesser General Public License (LGPL), version 2 or later. Original license headers are preserved in the source files.

---

## 2. Apache Batik (`org.apache.xmlgraphics:batik-svggen`)

- **Origin**: The Apache Software Foundation (https://xmlgraphics.apache.org/batik/).
- **Usage**: Runtime dependency declared in `pom.xml` and bundled into the executable shaded JAR to support SVG export in `JSurface.doExportSVG(File)`.
- **License**: Apache License, Version 2.0 (https://www.apache.org/licenses/LICENSE-2.0).

---

## 3. JUnit 5 (`org.junit.jupiter:junit-jupiter`)

- **Origin**: The JUnit Team (https://junit.org/junit5/).
- **Usage**: Test-scope dependency only (not packaged in the runtime JAR).
- **License**: Eclipse Public License v2.0 (https://www.eclipse.org/legal/epl-v20.html).
