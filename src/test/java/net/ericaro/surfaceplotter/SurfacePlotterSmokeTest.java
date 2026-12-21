package net.ericaro.surfaceplotter;

import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.awt.Color;
import java.awt.Graphics2D;
import java.awt.image.BufferedImage;
import java.io.File;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.ResourceBundle;
import java.util.concurrent.TimeUnit;

import javax.swing.SwingUtilities;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.Timeout;
import org.junit.jupiter.api.io.TempDir;

import ch.eth.chab.modlab.esvis.function.TestFunctionControl;
import ch.eth.chab.modlab.esvis.function.TestFunctionControl.TestFunctionType;
import ch.eth.chab.modlab.esvis.gui.FitnessChartPanel;
import net.ericaro.surfaceplotter.point.Point3D;
import net.ericaro.surfaceplotter.surface.JSurface;
import net.ericaro.surfaceplotter.surface.SurfaceModel.PlotType;

class SurfacePlotterSmokeTest {

	@Test
	void resourceBundlesLoadRequiredKeys() {
		ResourceBundle panelBundle = ResourceBundle.getBundle("net.ericaro.surfaceplotter.JSurfacePanel");
		assertNotNull(panelBundle.getString("title.text"));
		assertNotNull(panelBundle.getString("surface.toolTipText"));
		assertNotNull(panelBundle.getString("configurationToggler.Name"));

		ResourceBundle configBundle = ResourceBundle.getBundle("net.ericaro.surfaceplotter.surface.VerticalConfigurationPanel");
		assertNotNull(configBundle.getString("label1.text"));
		assertNotNull(configBundle.getString("surfaceType.text"));
		assertNotNull(configBundle.getString("spectrumMode.text"));
	}

	@Test
	void surfaceModelPlotsAndRendersOffscreenAndExportsPngAndSvg(@TempDir Path tempDir) throws Exception {
		TestFunctionControl.setType(TestFunctionType.Sphere);

		DefaultSurfaceModel model = new DefaultSurfaceModel();
		model.setXMin(-5);
		model.setXMax(5);
		model.setYMin(-5);
		model.setYMax(5);
		model.setCalcDivisions(10);
		model.setDispDivisions(10);
		model.setPlotFunction12(true, false);
		model.setMapper(new Mapper() {
			@Override
			public float f1(float x, float y) {
				return TestFunctionControl.compute(x, y);
			}

			@Override
			public float f2(float x, float y) {
				return Float.NaN;
			}
		});
		model.plot().run();
		model.setZMin(TestFunctionControl.getMinValue());
		model.setZMax(TestFunctionControl.getMaxValue());

		assertTrue(model.isDataAvailable());
		assertNotNull(model.getSurfaceVertex());

		JSurface surface = new JSurface(model);
		surface.setBounds(0, 0, 320, 240);
		Point3D pt = new Point3D(1.0, 2.0, 5.0, Color.MAGENTA);
		surface.addPoint(pt);
		surface.setPointColor(1.0, 2.0, Color.PINK);
		surface.setPointColor(999.0, 999.0, Color.RED); // missing point must not throw
		surface.setTrajectory(List.of(new Point3D(3.0, 3.0, 18.0), new Point3D(1.0, 1.0, 2.0), new Point3D(0.1, 0.1, 0.02)));
		surface.setOptimumMarkers(List.of(new Point3D(0.0, 0.0, 0.0)));
		surface.setShowLineage(true);
		surface.setLineageSegments(List.<Point3D[]>of(new Point3D[] { new Point3D(2.0, 2.0, 8.0), pt }));

		BufferedImage image = new BufferedImage(320, 240, BufferedImage.TYPE_INT_RGB);
		Graphics2D g2d = image.createGraphics();
		try {
			// Render 3D surface + overlays
			surface.paintComponent(g2d);
			// Render 2D contour + overlays
			model.setPlotType(PlotType.CONTOUR);
			surface.paintComponent(g2d);
			// Render 2D density + overlays
			model.setPlotType(PlotType.DENSITY);
			surface.paintComponent(g2d);
			model.setPlotType(PlotType.SURFACE);
		} finally {
			g2d.dispose();
		}

		File pngFile = tempDir.resolve("surface-test.png").toFile();
		surface.doExportPNG(pngFile);
		assertTrue(pngFile.exists());
		assertTrue(pngFile.length() > 0);

		File svgFile = tempDir.resolve("surface-test.svg").toFile();
		surface.doExportSVG(svgFile);
		assertTrue(svgFile.exists());
		String svgContent = Files.readString(svgFile.toPath());
		assertFalse(svgContent.isEmpty());
		assertTrue(svgContent.contains("<svg"));

		surface.removePoint(pt);
		surface.clearPoints();
	}

	@Test
	void fitnessChartRendersEmptyLinearAndLogScales() {
		FitnessChartPanel chart = new FitnessChartPanel();
		chart.setSize(280, 180);

		BufferedImage img = new BufferedImage(280, 180, BufferedImage.TYPE_INT_RGB);
		Graphics2D g2d = img.createGraphics();
		try {
			chart.paint(g2d);
			chart.setHistory(List.of(42.0, 18.5, 4.2, 0.35, 0.02), List.of(80.0, 45.0, 15.0, 4.1, 1.2));
			chart.paint(g2d);
			chart.setLogScale(true);
			chart.paint(g2d);
			// Negative fitness series (e.g. Styblinski-Tang) in log mode must not throw
			chart.setHistory(List.of(-10.0, -45.0, -72.0, -78.3), List.of(5.0, -20.0, -55.0, -70.0));
			chart.paint(g2d);
		} finally {
			g2d.dispose();
		}
	}

	@Test
	@Timeout(value = 10, unit = TimeUnit.SECONDS)
	void plotRunOnEventDispatchThreadDoesNotDeadlock() throws Exception {
		TestFunctionControl.setType(TestFunctionType.Sphere);

		DefaultSurfaceModel model = new DefaultSurfaceModel();
		model.setXMin(-5);
		model.setXMax(5);
		model.setYMin(-5);
		model.setYMax(5);
		model.setCalcDivisions(10);
		model.setDispDivisions(10);
		model.setPlotFunction12(true, false);
		model.setMapper(new Mapper() {
			@Override
			public float f1(float x, float y) {
				return TestFunctionControl.compute(x, y);
			}

			@Override
			public float f2(float x, float y) {
				return Float.NaN;
			}
		});

		SwingUtilities.invokeAndWait(() -> model.plot().run());
		assertTrue(model.isDataAvailable());
		assertNotNull(model.getSurfaceVertex());
	}
}
