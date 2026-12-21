package ch.eth.chab.modlab.esvis.function;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.Test;

import ch.eth.chab.modlab.esvis.function.TestFunctionControl.TestFunctionType;

class TestFunctionControlTest {

	@AfterEach
	void restoreDefaults() {
		TestFunctionControl.setType(TestFunctionType.Griewangk);
	}

	@Test
	void sphereGlobalMinimumAtOrigin() {
		TestFunctionControl.setType(TestFunctionType.Sphere);
		assertEquals(0.0f, TestFunctionControl.compute(0.0f, 0.0f), 1e-6f);
		assertEquals(13.0f, TestFunctionControl.compute(2.0f, -3.0f), 1e-6f);
	}

	@Test
	void rosenbrockGlobalMinimumAtOneOne() {
		TestFunctionControl.setType(TestFunctionType.Rosenbrock);
		assertEquals(0.0f, TestFunctionControl.compute(1.0f, 1.0f), 1e-6f);
		assertEquals(1.0f, TestFunctionControl.compute(0.0f, 0.0f), 1e-6f);
	}

	@Test
	void rastriginGlobalMinimumAtOrigin() {
		TestFunctionControl.setType(TestFunctionType.Rastrigin);
		assertEquals(0.0f, TestFunctionControl.compute(0.0f, 0.0f), 1e-5f);
		assertTrue(TestFunctionControl.compute(0.5f, 0.5f) > 0.0f);
	}

	@Test
	void griewangkGlobalMinimumAtOrigin() {
		TestFunctionControl.setType(TestFunctionType.Griewangk);
		assertEquals(0.0f, TestFunctionControl.compute(0.0f, 0.0f), 1e-6f);
		assertTrue(TestFunctionControl.compute(1.5f, -2.5f) > 0.0f);
	}

	@Test
	void schafferGlobalMinimumAtOrigin() {
		TestFunctionControl.setType(TestFunctionType.Schaffer);
		assertEquals(0.0f, TestFunctionControl.compute(0.0f, 0.0f), 1e-6f);
		assertTrue(TestFunctionControl.compute(1.0f, 2.0f) >= 0.0f);
	}

	@Test
	void ackleyGlobalMinimumAtOrigin() {
		TestFunctionControl.setType(TestFunctionType.Ackley);
		assertEquals(0.0, TestFunctionControl.evaluate(0.0, 0.0), 1e-6);
		assertTrue(TestFunctionControl.evaluate(2.0, -2.0) > 0.0);
	}

	@Test
	void himmelblauFourGlobalMinima() {
		TestFunctionControl.setType(TestFunctionType.Himmelblau);
		assertEquals(0.0, TestFunctionControl.evaluate(3.0, 2.0), 1e-6);
		assertEquals(0.0, TestFunctionControl.evaluate(-2.805118, 3.131312), 1e-4);
		assertEquals(0.0, TestFunctionControl.evaluate(-3.779310, -3.283186), 1e-4);
		assertEquals(0.0, TestFunctionControl.evaluate(3.584428, -1.848126), 1e-4);
	}

	@Test
	void styblinskiTangNegativeGlobalMinimum() {
		TestFunctionControl.setType(TestFunctionType.StyblinskiTang);
		double minZ = TestFunctionControl.evaluate(-2.903534, -2.903534);
		assertEquals(-78.33233, minZ, 1e-3);

		// Verify negative maxValue tracking works (regression for Float.MIN_VALUE bug)
		TestFunctionControl.compute(-2.9f, -2.9f);
		assertTrue(TestFunctionControl.getMaxValue() < 0.0f);
		assertTrue(TestFunctionControl.getMinValue() < 0.0f);
	}

	@Test
	void metadataIsPopulatedForAllFunctions() {
		for (TestFunctionType type : TestFunctionType.values()) {
			assertFalse(type.getFormula().isBlank());
			assertFalse(type.getOptimumInfo().isBlank());
			assertTrue(type.getRecommendedBound() > 0);
			assertTrue(type.getGlobalMinima().length >= 1);
		}
	}

	@Test
	void tracksMinAndMaxBoundsAcrossEvaluations() {
		TestFunctionControl.setType(TestFunctionType.Sphere);
		TestFunctionControl.compute(1.0f, 0.0f); // 1
		TestFunctionControl.compute(3.0f, 4.0f); // 25
		TestFunctionControl.compute(0.0f, 0.0f); // 0

		assertEquals(0.0f, TestFunctionControl.getMinValue(), 1e-6f);
		assertEquals(25.0f, TestFunctionControl.getMaxValue(), 1e-6f);

		// evaluate() must not alter tracked bounds
		TestFunctionControl.evaluate(100.0, 100.0);
		assertEquals(25.0f, TestFunctionControl.getMaxValue(), 1e-6f);

		TestFunctionControl.resetBounds();
		TestFunctionControl.compute(2.0f, 0.0f); // 4
		assertEquals(4.0f, TestFunctionControl.getMinValue(), 1e-6f);
		assertEquals(4.0f, TestFunctionControl.getMaxValue(), 1e-6f);
	}
}
