# Contributing

Thank you for your interest in contributing to **Evolution Strategies Visualization**!

## Development Setup

1. **Install JDK 21+ (LTS)** (e.g., Eclipse Temurin JDK 21 or JDK 25).
2. **Import into your IDE**: Open `pom.xml` as a Maven project in IntelliJ IDEA, VS Code (Extension Pack for Java), or Eclipse.
3. **Verify the build locally**:
   ```bash
   ./mvnw clean verify
   ```
   On Windows PowerShell:
   ```powershell
   .\mvnw.cmd clean verify
   ```

## Common Commands

| Task | Command (macOS/Linux) | Command (Windows) |
| :--- | :--- | :--- |
| Build & run | `./mvnw clean package && java -jar target/evolution-strategies-visualization-1.0.0.jar` | `.\build.ps1` |
| Compile only | `./mvnw compile` | `.\mvnw.cmd compile` |
| Run unit tests | `./mvnw test` | `.\build.ps1 test` (or `.\mvnw.cmd test`) |
| Build executable JAR | `./mvnw clean package` | `.\build.ps1 build` (or `.\mvnw.cmd clean package`) |
| Run locally via Maven | `./mvnw compile exec:java` | `.\mvnw.cmd compile exec:java` |
| Run packaged JAR | `java -jar target/evolution-strategies-visualization-1.0.0.jar` | `.\build.ps1 run` |
| Generate Javadoc | `./mvnw javadoc:javadoc` | `.\build.ps1 javadoc` (or `.\mvnw.cmd javadoc:javadoc`) |

## Extending the Application

### Adding a New Benchmark Function

1. Add a new enum constant to `TestFunctionControl.TestFunctionType` in `src/main/java/ch/eth/chab/modlab/esvis/function/TestFunctionControl.java`.
2. Add its formula branch in `TestFunctionControl.compute(float x, float y)`.
3. The radio button in `GUIControl` is generated dynamically from `TestFunctionType.values()`, so no GUI wiring changes are needed.
4. Add a unit test in `src/test/java/ch/eth/chab/modlab/esvis/function/TestFunctionControlTest.java` verifying its known minimum and sample values.

### Adjusting Evolution Strategies Parameters

Default ES parameters live in `src/main/java/ch/eth/chab/modlab/esvis/es/ESControl.java`:
- `popSize` (default `200`)
- `noParents` (default `3`)
- `mutationStrength` (default `5`)
- `keepParents` (default `true`)
- `rwSelection` (default `false` — `false` uses elitist selection, `true` uses roulette-wheel selection)

## Code Quality Guidelines

- Ensure `./mvnw clean verify` passes with **zero** compiler warnings (`-Xlint:deprecation` and `-Xlint:unchecked` are enabled in `pom.xml`).
- Keep Swing UI mutations on the Event Dispatch Thread (EDT).
- Preserve existing LGPL license headers on files under `net.ericaro.surfaceplotter`.
- Add or update JUnit 5 tests for any behavioral changes.
