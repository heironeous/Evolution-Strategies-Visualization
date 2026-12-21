package ch.eth.chab.modlab.esvis.es;

import java.awt.Color;

import ch.eth.chab.modlab.esvis.function.TestFunctionControl;
import net.ericaro.surfaceplotter.point.Point3D;

/**
 * Represents a single candidate solution (organism) in the 2D search space,
 * with fitness value stored in the z coordinate (lower is better) and optional
 * parent coordinates for lineage visualization.
 */
public class Organism extends Point3D implements Comparable<Organism> {

	public static enum PointType {
		PREVIOUS, CURRENT, PARENT, BEST
	}

	public static final Color BEST_COLOR = new Color(0, 180, 70);

	private PointType pt = PointType.CURRENT;
	private Point3D parentOrigin = null;

	public Organism(double x, double y) {
		super(x, y, 0);
		computeZ();
	}

	public Organism(Organism o) {
		super(o.getX(), o.getY(), o.getZ());
		this.pt = o.pt;
		this.parentOrigin = o.parentOrigin;
		setDrawRadius(o.getDrawRadius());
		setColor(o.getColor());
	}

	public PointType getPointType() {
		return pt;
	}

	public void setPointType(PointType pt) {
		this.pt = pt;
		switch (pt) {
		case PREVIOUS:
			setDrawRadius(5);
			break;
		case CURRENT:
			setDrawRadius(6);
			break;
		case PARENT:
			setDrawRadius(8);
			break;
		case BEST:
			setDrawRadius(10);
			break;
		}
	}

	public Point3D getParentOrigin() {
		return parentOrigin;
	}

	public void setParentOrigin(Point3D parentOrigin) {
		this.parentOrigin = parentOrigin;
	}

	@Override
	public int compareTo(Organism o) {
		return Double.compare(this.getZ(), o.getZ());
	}

	private void computeZ() {
		setZD(TestFunctionControl.evaluate(getX(), getY()));
	}

	/**
	 * Re-evaluates this organism's fitness against the currently selected test function.
	 */
	public void recomputeZ() {
		computeZ();
		if (parentOrigin != null) {
			parentOrigin = new Point3D(
					parentOrigin.getX(),
					parentOrigin.getY(),
					TestFunctionControl.evaluate(parentOrigin.getX(), parentOrigin.getY()));
		}
	}

	public Organism moveOrganism(double dx, double dy) {
		Organism child = new Organism(getX() + dx, getY() + dy);
		child.setParentOrigin(new Point3D(getX(), getY(), getZ()));
		return child;
	}

	public Organism moveOrganismClamped(double dx, double dy, double minX, double minY, double maxX, double maxY) {
		double nx = Math.max(minX, Math.min(maxX, getX() + dx));
		double ny = Math.max(minY, Math.min(maxY, getY() + dy));
		Organism child = new Organism(nx, ny);
		child.setParentOrigin(new Point3D(getX(), getY(), getZ()));
		return child;
	}

	@Override
	public String toString() {
		return String.format("X:%6.2f  Y:%6.2f  Z:%8.3f", getX(), getY(), getZ());
	}

	public void setDefaultTypeColor() {
		setColor(getOrganismColor());
	}

	public Color getOrganismColor() {
		switch (getPointType()) {
		case PREVIOUS:
			return Color.GRAY;
		case CURRENT:
			return Color.BLACK;
		case PARENT:
			return Color.PINK;
		case BEST:
			return BEST_COLOR;
		default:
			return Color.BLACK;
		}
	}
}
