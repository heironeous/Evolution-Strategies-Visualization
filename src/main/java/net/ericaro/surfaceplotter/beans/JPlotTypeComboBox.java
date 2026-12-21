/*
       ____  _____  ___  ____    __      ____  _____  _    _  ____  ____ 
      (  _ \(  _  )/ __)( ___)  /__\    (  _ \(  _  )( \/\/ )( ___)(  _ \
       )(_) ))(_)(( (__  )__)  /(__)\    )___/ )(_)(  )    (  )__)  )   /
      (____/(_____)\___)(____)(__)(__)  (__)  (_____)(__/\__)(____)(_)\_)

* Created 20 mai 2011 by : eric@doceapower.com
* Copyright Docea Power 2011
* Any reproduction or distribution prohibited without express written permission from Docea Power
***************************************************************************
*/
package net.ericaro.surfaceplotter.beans;

import net.ericaro.surfaceplotter.surface.SurfaceModel.PlotType;

/**
 * @author eric
 *
 */
@SuppressWarnings("serial")
public class JPlotTypeComboBox extends JEnumComboBox<PlotType> {
	
	
	
	String[] labels;
	
	/**
	 * 
	 */
	public JPlotTypeComboBox() {
		super(PlotType.values(), "plotType");
		labels = new String[PlotType.values().length];
		for (int i = 0; i < PlotType.values().length; i++)
			labels[i] = PlotType.values()[i].getPropertyName() ;
	}

	
	
	
	public String getContourLabel() {
		return getEnumLabel(PlotType.CONTOUR);
	}
	
	public String getDensityLabel() {
		return getEnumLabel(PlotType.DENSITY);
	}

	
	@Override protected String getEnumLabel(PlotType value) {
		return labels[value.ordinal()];
	}

	public String getSurfaceLabel() {
		return getEnumLabel(PlotType.SURFACE);
	}
	
	public String getWireframeLabel() {
		return getEnumLabel(PlotType.WIREFRAME);
	}

	public void setContourLabel(String contourLabel) {
		firePropertyChange("contourLabel", getContourLabel(), setEnumLabel(PlotType.CONTOUR, contourLabel));
	}

	public void setDensityLabel(String densityLabel) {
		firePropertyChange("densityLabel", getDensityLabel(), setEnumLabel(PlotType.DENSITY, densityLabel));
	}

	protected String setEnumLabel(PlotType value, String newValue) {
		labels[value.ordinal()] = newValue;
		return newValue;
	}
	
	
	public void setSurfaceLabel(String surfaceLabel) {
		firePropertyChange("surfaceLabel", getSurfaceLabel(), setEnumLabel(PlotType.SURFACE, surfaceLabel));
	}

	public void setWireframeLabel(String wireframeLabel) {
		firePropertyChange("wireframeLabel", getWireframeLabel(), setEnumLabel(PlotType.WIREFRAME, wireframeLabel));
	}
	
	

}
