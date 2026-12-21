package ch.eth.chab.modlab.esvis.function;

/**
 * Evaluates classic 2D mathematical optimization benchmark functions and tracks
 * observed Z-value bounds for 3D surface scaling.
 */
public class TestFunctionControl {

	/**
	 * Supported 2D minimization benchmark functions with display metadata,
	 * recommended domain bounds, and theoretical global minima coordinates.
	 */
	public static enum TestFunctionType {
		Griewangk(
				"f(x,y) = (x² + y²)/4000 - cos(x)·cos(y/√2) + 1",
				"Global min: f(0, 0) = 0",
				25,
				new double[][] { { 0.0, 0.0 } }),
		Rastrigin(
				"f(x,y) = 20 + x² - 10·cos(2πx) + y² - 10·cos(2πy)",
				"Global min: f(0, 0) = 0",
				5,
				new double[][] { { 0.0, 0.0 } }),
		Rosenbrock(
				"f(x,y) = 100·(y - x²)² + (1 - x)²",
				"Global min: f(1, 1) = 0",
				3,
				new double[][] { { 1.0, 1.0 } }),
		Schaffer(
				"f(x,y) = 0.5 + (sin²(x² - y²) - 0.5) / (1 + 0.001·(x² + y²))²",
				"Global min: f(0, 0) = 0",
				25,
				new double[][] { { 0.0, 0.0 } }),
		Sphere(
				"f(x,y) = x² + y²",
				"Global min: f(0, 0) = 0",
				10,
				new double[][] { { 0.0, 0.0 } }),
		Ackley(
				"f(x,y) = -20·exp(-0.2·√(0.5·(x²+y²))) - exp(0.5·(cos 2πx + cos 2πy)) + e + 20",
				"Global min: f(0, 0) = 0",
				10,
				new double[][] { { 0.0, 0.0 } }),
		Himmelblau(
				"f(x,y) = (x² + y - 11)² + (x + y² - 7)²",
				"4 global minima = 0, e.g. (3, 2)",
				6,
				new double[][] {
						{ 3.0, 2.0 },
						{ -2.805118, 3.131312 },
						{ -3.779310, -3.283186 },
						{ 3.584428, -1.848126 }
				}),
		StyblinskiTang(
				"f(x,y) = 0.5·((x⁴ - 16x² + 5x) + (y⁴ - 16y² + 5y))",
				"Global min: f(-2.904, -2.904) ≈ -78.332",
				5,
				new double[][] { { -2.903534, -2.903534 } });

		private final String formula;
		private final String optimumInfo;
		private final int recommendedBound;
		private final double[][] globalMinima;

		TestFunctionType(String formula, String optimumInfo, int recommendedBound, double[][] globalMinima) {
			this.formula = formula;
			this.optimumInfo = optimumInfo;
			this.recommendedBound = recommendedBound;
			this.globalMinima = globalMinima;
		}

		public String getFormula() {
			return formula;
		}

		public String getOptimumInfo() {
			return optimumInfo;
		}

		public int getRecommendedBound() {
			return recommendedBound;
		}

		/**
		 * Returns the known global minima coordinates as {@code {x, y}} pairs.
		 */
		public double[][] getGlobalMinima() {
			double[][] copy = new double[globalMinima.length][2];
			for (int i = 0; i < globalMinima.length; i++) {
				copy[i][0] = globalMinima[i][0];
				copy[i][1] = globalMinima[i][1];
			}
			return copy;
		}
	}

	private static float maxValue = -Float.MAX_VALUE;
	private static float minValue = Float.MAX_VALUE;
	private static TestFunctionType type = TestFunctionType.Griewangk;

	/**
	 * Evaluates the active test function at (x, y) without modifying surface Z-bound tracking.
	 *
	 * @param x x coordinate
	 * @param y y coordinate
	 * @return function value z = f(x, y)
	 */
	public static double evaluate(double x, double y) {
		switch (type) {
		case Griewangk:
			return (x * x + y * y) / 4000.0 - Math.cos(x) * Math.cos(y / Math.sqrt(2.0)) + 1.0;
		case Schaffer: {
			double temp = Math.sin(x * x - y * y);
			double temp2 = 1.0 + 0.001 * (x * x + y * y);
			return 0.5 + (temp * temp - 0.5) / (temp2 * temp2);
		}
		case Rastrigin:
			return 20.0 + x * x - 10.0 * Math.cos(2.0 * Math.PI * x)
					+ y * y - 10.0 * Math.cos(2.0 * Math.PI * y);
		case Rosenbrock:
			return 100.0 * (y - x * x) * (y - x * x) + (1.0 - x) * (1.0 - x);
		case Sphere:
			return x * x + y * y;
		case Ackley: {
			double term1 = -20.0 * Math.exp(-0.2 * Math.sqrt(0.5 * (x * x + y * y)));
			double term2 = -Math.exp(0.5 * (Math.cos(2.0 * Math.PI * x) + Math.cos(2.0 * Math.PI * y)));
			return term1 + term2 + Math.E + 20.0;
		}
		case Himmelblau: {
			double a = x * x + y - 11.0;
			double b = x + y * y - 7.0;
			return a * a + b * b;
		}
		case StyblinskiTang: {
			double x2 = x * x;
			double y2 = y * y;
			return 0.5 * ((x2 * x2 - 16.0 * x2 + 5.0 * x) + (y2 * y2 - 16.0 * y2 + 5.0 * y));
		}
		default:
			return 0.0;
		}
	}

	/**
	 * Computes the active test function at (x, y) as a double and updates tracked Z-bounds.
	 */
	public static double compute(double x, double y) {
		return compute((float) x, (float) y);
	}

	/**
	 * Computes the active test function at (x, y) as a float and updates tracked Z-bounds.
	 */
	public static float compute(float x, float y) {
		float ret = (float) evaluate(x, y);
		if (Float.isFinite(ret)) {
			if (ret > maxValue) {
				maxValue = ret;
			}
			if (ret < minValue) {
				minValue = ret;
			}
		}
		return ret;
	}

	public static float getMaxValue() {
		return maxValue;
	}

	public static float getMinValue() {
		return minValue;
	}

	public static TestFunctionType getType() {
		return type;
	}

	public static void resetBounds() {
		maxValue = -Float.MAX_VALUE;
		minValue = Float.MAX_VALUE;
	}

	public static void setType(TestFunctionType type) {
		TestFunctionControl.type = type;
		resetBounds();
	}
}
