package ch.eth.chab.modlab.esvis.control;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

import ch.eth.chab.modlab.esvis.es.ESControl;
import ch.eth.chab.modlab.esvis.es.Organism;
import ch.eth.chab.modlab.esvis.function.TestFunctionControl;
import ch.eth.chab.modlab.esvis.gui.GUIControl;
import net.ericaro.surfaceplotter.point.Point3D;

/**
 * Application controller coordinating actions between {@link GUIControl} and {@link ESControl}.
 */
public class Control {

	public static void initialize() {
		GUIControl.initializeGUI();
		ESControl.setBounds(GUIControl.getBounds());
		refreshOptimumMarkers();
		GUIControl.refreshTelemetry();
	}

	public static void popInitialize() {
		ESControl.setBounds(GUIControl.getBounds());
		ESControl.reset();
		refreshPlotFromES();
	}

	public static void step() {
		ESControl.setBounds(GUIControl.getBounds());
		ESControl.step();
		refreshPlotFromES();
	}

	public static void stepGeneration() {
		ESControl.setBounds(GUIControl.getBounds());
		ESControl.stepGeneration();
		refreshPlotFromES();
	}

	public static void clear() {
		ESControl.clear();
		GUIControl.clearShownPoints();
		GUIControl.setTrajectory(Collections.emptyList());
		GUIControl.setLineageSegments(Collections.emptyList());
		GUIControl.refreshTelemetry();
	}

	public static void reset() {
		ESControl.setBounds(GUIControl.getBounds());
		ESControl.reset();
		refreshPlotFromES();
	}

	public static void onBoundsChanged() {
		ESControl.setBounds(GUIControl.getBounds());
	}

	public static void onFunctionChanged() {
		ESControl.setBounds(GUIControl.getBounds());
		refreshOptimumMarkers();
		if (ESControl.isInitialized()) {
			ESControl.recomputeForCurrentFunction();
			refreshPlotFromES();
		} else {
			GUIControl.refreshTelemetry();
		}
	}

	private static void refreshOptimumMarkers() {
		double[][] minima = TestFunctionControl.getType().getGlobalMinima();
		List<Point3D> markers = new ArrayList<>(minima.length);
		for (double[] xy : minima) {
			double z = TestFunctionControl.evaluate(xy[0], xy[1]);
			markers.add(new Point3D(xy[0], xy[1], z));
		}
		GUIControl.setOptimumMarkers(markers);
	}

	private static void refreshPlotFromES() {
		GUIControl.clearShownPoints();
		GUIControl.showPoints(ESControl.getPrevOrganisms());
		List<Organism> current = ESControl.getCurrentOrganisms();
		GUIControl.showPoints(current);
		GUIControl.showPoints(ESControl.getParents());

		List<Point3D[]> lineage = new ArrayList<>();
		for (Organism o : current) {
			Point3D origin = o.getParentOrigin();
			if (origin != null) {
				lineage.add(new Point3D[] { origin, o });
			}
		}
		GUIControl.setLineageSegments(lineage);
		GUIControl.setTrajectory(ESControl.getBestTrajectory());

		Organism best = ESControl.getBestOrganism();
		if (best != null) {
			GUIControl.showPoints(Collections.singletonList(best));
		}
		GUIControl.refreshTelemetry();
	}
}
