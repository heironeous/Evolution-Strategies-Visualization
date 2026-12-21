package net.ericaro.surfaceplotter.point;

import java.util.ArrayList;
import java.util.List;

/**
 * Lightweight 2D KD-Tree spatial index for {@link Point3D} instances indexed by their (x, y) coordinates.
 * <p>
 * Replaces the legacy JavaML {@code KDTree} dependency so the plotter has no external machine-learning
 * library requirements and safely handles duplicate (x, y) coordinates as well as missing-key lookups.
 */
public class PointKDTree {

	private static final class Node {
		final double x;
		final double y;
		final List<Point3D> points = new ArrayList<>();
		Node left;
		Node right;

		Node(Point3D point) {
			this.x = point.getX();
			this.y = point.getY();
			this.points.add(point);
		}
	}

	private Node root;
	private int size;

	/**
	 * Inserts a point into the spatial index.
	 *
	 * @param point the point to insert (ignored if {@code null})
	 */
	public void insert(Point3D point) {
		if (point == null) {
			return;
		}
		root = insert(root, point, 0);
		size++;
	}

	private Node insert(Node node, Point3D point, int depth) {
		if (node == null) {
			return new Node(point);
		}
		if (Double.compare(node.x, point.getX()) == 0 && Double.compare(node.y, point.getY()) == 0) {
			node.points.add(point);
			return node;
		}
		boolean splitX = (depth % 2) == 0;
		double cmp = splitX ? Double.compare(point.getX(), node.x) : Double.compare(point.getY(), node.y);
		if (cmp < 0) {
			node.left = insert(node.left, point, depth + 1);
		} else {
			node.right = insert(node.right, point, depth + 1);
		}
		return node;
	}

	/**
	 * Searches for a point at the exact (x, y) coordinates.
	 *
	 * @param x the x coordinate
	 * @param y the y coordinate
	 * @return the most recently inserted {@link Point3D} at (x, y), or {@code null} if none exists
	 */
	public Point3D search(double x, double y) {
		Node node = findNode(root, x, y, 0);
		if (node == null || node.points.isEmpty()) {
			return null;
		}
		return node.points.get(node.points.size() - 1);
	}

	/**
	 * Returns all points stored at the exact (x, y) coordinates.
	 *
	 * @param x the x coordinate
	 * @param y the y coordinate
	 * @return list of points at (x, y), or an empty list if none exist
	 */
	public List<Point3D> searchAll(double x, double y) {
		Node node = findNode(root, x, y, 0);
		if (node == null) {
			return List.of();
		}
		return new ArrayList<>(node.points);
	}

	private Node findNode(Node node, double x, double y, int depth) {
		if (node == null) {
			return null;
		}
		if (Double.compare(node.x, x) == 0 && Double.compare(node.y, y) == 0) {
			return node;
		}
		boolean splitX = (depth % 2) == 0;
		double cmp = splitX ? Double.compare(x, node.x) : Double.compare(y, node.y);
		if (cmp < 0) {
			return findNode(node.left, x, y, depth + 1);
		}
		return findNode(node.right, x, y, depth + 1);
	}

	/**
	 * Removes all points located at the exact (x, y) coordinates.
	 *
	 * @param x the x coordinate
	 * @param y the y coordinate
	 */
	public void delete(double x, double y) {
		Node node = findNode(root, x, y, 0);
		if (node != null && !node.points.isEmpty()) {
			size -= node.points.size();
			node.points.clear();
		}
	}

	/**
	 * Removes a specific point instance from the index.
	 *
	 * @param point the point to remove (ignored if {@code null})
	 */
	public void delete(Point3D point) {
		if (point == null) {
			return;
		}
		Node node = findNode(root, point.getX(), point.getY(), 0);
		if (node != null && node.points.remove(point)) {
			size--;
		}
	}

	/**
	 * Returns all points whose (x, y) coordinates fall within the inclusive rectangle
	 * {@code [minX, maxX] x [minY, maxY]}.
	 *
	 * @param minX lower x bound (inclusive)
	 * @param minY lower y bound (inclusive)
	 * @param maxX upper x bound (inclusive)
	 * @param maxY upper y bound (inclusive)
	 * @return list of matching points
	 */
	public List<Point3D> range(double minX, double minY, double maxX, double maxY) {
		List<Point3D> results = new ArrayList<>();
		range(root, minX, minY, maxX, maxY, 0, results);
		return results;
	}

	private void range(Node node, double minX, double minY, double maxX, double maxY, int depth, List<Point3D> results) {
		if (node == null) {
			return;
		}
		if (!node.points.isEmpty()
				&& node.x >= minX && node.x <= maxX
				&& node.y >= minY && node.y <= maxY) {
			results.addAll(node.points);
		}
		boolean splitX = (depth % 2) == 0;
		double splitVal = splitX ? node.x : node.y;
		double low = splitX ? minX : minY;
		double high = splitX ? maxX : maxY;

		if (low < splitVal) {
			range(node.left, minX, minY, maxX, maxY, depth + 1, results);
		}
		if (high >= splitVal) {
			range(node.right, minX, minY, maxX, maxY, depth + 1, results);
		}
	}

	/**
	 * Removes all points from the index.
	 */
	public void clear() {
		root = null;
		size = 0;
	}

	/**
	 * Returns the number of points currently stored in the index.
	 *
	 * @return the point count
	 */
	public int size() {
		return size;
	}

	/**
	 * Returns {@code true} if the index contains no points.
	 *
	 * @return {@code true} if empty
	 */
	public boolean isEmpty() {
		return size == 0;
	}
}
