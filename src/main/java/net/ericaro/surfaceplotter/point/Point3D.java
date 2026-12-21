package net.ericaro.surfaceplotter.point;

import java.awt.Color;

/**
 * This is a class for putting points on the plot
 * @author Aral Can Kaymaz
 *
 */
public class Point3D {
	private Color col;
	private double[] coords;
	private int drawRadius = 5;
	
	

	public int getDrawRadius() {
		return drawRadius;
	}
	public void setDrawRadius(int drawRadius) {
		this.drawRadius = drawRadius;
	}
	public Point3D(double x, double y, double z){
		col = Color.ORANGE;
		coords = new double[3];
		coords[0] = x;
		coords[1] = y;
		coords[2] = z;
	}
	public Point3D(double x, double y, double z, Color col){
		this.col = col;
		coords = new double[3];
		coords[0] = x;
		coords[1] = y;
		coords[2] = z;
	}

	public Color getColor(){
		return col;
	}
	public double getX(){return coords[0];}
	public double getY(){return coords[1];}
	public double getZ(){return coords[2];}
	
	public float getXF(){return (float)coords[0];}
	public float getYF(){return (float)coords[1];}
	public float getZF(){return (float)coords[2];}
	

	public void moveD(double dx, double dy, double dz){
		coords[0]+=dx;
		coords[1]+=dy;
		coords[2]+=dz;
	}
	
	public void moveF(float dx, float dy, float dz){
		coords[0]+=dx;
		coords[1]+=dy;
		coords[2]+=dz;
	}
	
	public void setColor(Color c){col = c;}

	public void setCoordsF(float x, float y, float z){
		coords[0]=x;
		coords[1]=y;
		coords[2]=z;
	}
	public void setCoordsD(double x, double y, double z){
		coords[0]=x;
		coords[1]=y;
		coords[2]=z;
	}
	
	public double[] getXYd(){
		double[] ret = new double[2];
		ret[0] = coords[0];
		ret[1] = coords[1];
		return ret;
	}

	public float[] getXYf(){
		float[] ret = new float[2];
		ret[0] = (float)coords[0];
		ret[1] = (float)coords[1];
		return ret;
	}

	public void setXF(float x){ coords[0] = x;}
	public void setYF(float y){ coords[1] = y;}
	public void setZF(float z){ coords[2] = z;}
	
	public void setXD(double x){ coords[0] = x;}
	public void setYD(double y){ coords[1] = y;}
	public void setZD(double z){ coords[2] = z;}
	/**
	 * This method computes the squared xy distance 
	 * @param x The target point's x value
	 * @param y The target point's y value
	 * @return <code>(this.x-x)*(this.x-x) + (this.y-y)*(this.y-y)</code>
	 */
	public float xySqDistF(float x, float y){
		return (float)xySqDistD(x, y);
	}
	
	public double xySqDistD(double x, double y){
		return (coords[0]-x)*(coords[0]-x) + (coords[1]-y)*(coords[1]-y);
	}
}
