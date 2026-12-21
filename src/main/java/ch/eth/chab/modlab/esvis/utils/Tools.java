package ch.eth.chab.modlab.esvis.utils;

import java.util.Random;

/**
 * Random number utilities supporting both non-deterministic and reproducible seeded runs.
 */
public class Tools {

	private static Random rng = new Random();

	/**
	 * Seeds the shared random number generator for deterministic, reproducible experiments.
	 *
	 * @param seed the seed value
	 */
	public static void setSeed(long seed) {
		rng = new Random(seed);
	}

	/**
	 * Resets the shared random number generator to a fresh non-deterministic instance.
	 */
	public static void resetRandomSeed() {
		rng = new Random();
	}

	public static double gaussianRandom(double mean, double std) {
		return rng.nextGaussian() * std + mean;
	}

	public static double uniformRandom() {
		return rng.nextDouble();
	}

	public static double uniformRandom(double low, double high) {
		return rng.nextDouble() * (high - low) + low;
	}

	public static int uniformRandom(int low, int high) {
		return (int) Math.round(uniformRandom((double) low, (double) high));
	}

	public static int nextInt(int bound) {
		return rng.nextInt(bound);
	}
}
