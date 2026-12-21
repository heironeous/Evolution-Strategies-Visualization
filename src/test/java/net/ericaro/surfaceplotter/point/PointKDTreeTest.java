package net.ericaro.surfaceplotter.point;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.awt.Color;
import java.util.List;

import org.junit.jupiter.api.Test;

class PointKDTreeTest {

	@Test
	void insertSearchRangeAndDelete() {
		PointKDTree tree = new PointKDTree();
		assertTrue(tree.isEmpty());

		Point3D p1 = new Point3D(-5.0, -5.0, 50.0, Color.BLACK);
		Point3D p2 = new Point3D(0.0, 0.0, 0.0, Color.PINK);
		Point3D p3 = new Point3D(4.0, 3.0, 25.0, Color.GRAY);
		Point3D p4 = new Point3D(20.0, 20.0, 800.0, Color.ORANGE);

		tree.insert(p1);
		tree.insert(p2);
		tree.insert(p3);
		tree.insert(p4);
		assertEquals(4, tree.size());

		assertEquals(p2, tree.search(0.0, 0.0));
		assertNull(tree.search(99.0, 99.0));

		List<Point3D> inBox = tree.range(-6.0, -6.0, 5.0, 5.0);
		assertEquals(3, inBox.size());
		assertTrue(inBox.contains(p1));
		assertTrue(inBox.contains(p2));
		assertTrue(inBox.contains(p3));

		tree.delete(p2);
		assertEquals(3, tree.size());
		assertNull(tree.search(0.0, 0.0));

		tree.delete(4.0, 3.0);
		assertEquals(2, tree.size());

		tree.clear();
		assertTrue(tree.isEmpty());
		assertEquals(0, tree.size());
	}

	@Test
	void handlesDuplicateCoordinatesSafely() {
		PointKDTree tree = new PointKDTree();
		Point3D first = new Point3D(1.0, 2.0, 5.0, Color.BLACK);
		Point3D second = new Point3D(1.0, 2.0, 5.0, Color.PINK);

		tree.insert(first);
		tree.insert(second);
		assertEquals(2, tree.size());
		assertNotNull(tree.search(1.0, 2.0));
		assertEquals(2, tree.searchAll(1.0, 2.0).size());
		assertEquals(2, tree.range(0.0, 0.0, 5.0, 5.0).size());

		tree.delete(first);
		assertEquals(1, tree.size());
		assertEquals(second, tree.search(1.0, 2.0));
	}
}
