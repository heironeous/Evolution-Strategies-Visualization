package ch.eth.chab.modlab.esvis.es;

import java.io.BufferedWriter;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.OutputStreamWriter;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Locale;

import ch.eth.chab.modlab.esvis.function.TestFunctionControl;
import ch.eth.chab.modlab.esvis.utils.Tools;
import net.ericaro.surfaceplotter.point.Point3D;

/**
 * Coordinates the Evolution Strategies state machine, hyperparameters,
 * selection/recombination/adaptation strategies, generation history, and CSV export.
 */
public class ESControl {

	public static enum State {
		INITIALIZE, SORT, SELECT, REPOPULATE
	}

	public static enum SelectionMode {
		ELITIST("Elitist (μ Best)"),
		ROULETTE_WHEEL("Roulette Wheel"),
		TOURNAMENT("Tournament (k=3)");

		private final String label;

		SelectionMode(String label) {
			this.label = label;
		}

		@Override
		public String toString() {
			return label;
		}
	}

	public static enum RecombinationMode {
		NONE("None (Asexual)"),
		INTERMEDIATE("Intermediate (Centroid)"),
		DISCRETE("Discrete (Coordinate)");

		private final String label;

		RecombinationMode(String label) {
			this.label = label;
		}

		@Override
		public String toString() {
			return label;
		}
	}

	public static enum AdaptationMode {
		RECHENBERG_1_5TH("Rechenberg 1/5th Rule"),
		DECAY("Exponential Decay"),
		FIXED("Fixed σ");

		private final String label;

		AdaptationMode(String label) {
			this.label = label;
		}

		@Override
		public String toString() {
			return label;
		}
	}

	/**
	 * Immutable snapshot of per-generation optimization metrics.
	 */
	public static final class GenerationRecord {
		public final int generation;
		public final double bestX;
		public final double bestY;
		public final double bestZ;
		public final double meanZ;
		public final double sigma;
		public final double successRate;

		public GenerationRecord(int generation, double bestX, double bestY, double bestZ,
				double meanZ, double sigma, double successRate) {
			this.generation = generation;
			this.bestX = bestX;
			this.bestY = bestY;
			this.bestZ = bestZ;
			this.meanZ = meanZ;
			this.sigma = sigma;
			this.successRate = successRate;
		}
	}

	private static final float ADAPTIVE_DECAY = 0.94f;
	private static final float RECHENBERG_FACTOR = 0.85f;
	private static final float MIN_ADAPTIVE_SIGMA = 0.005f;
	private static final float MAX_ADAPTIVE_SIGMA = 50.0f;
	private static final int MAX_HISTORY = 500;

	private static State nextState = State.INITIALIZE;
	private static Population currentPop;
	private static SelectionMode selectionMode = SelectionMode.ELITIST;
	private static RecombinationMode recombinationMode = RecombinationMode.INTERMEDIATE;
	private static AdaptationMode adaptationMode = AdaptationMode.RECHENBERG_1_5TH;

	private static int popSize = 100;
	private static int noParents = 5;
	private static float mutationStrength = 2.5f;
	private static float effectiveMutationStrength = 2.5f;
	private static float xl = -25f, xh = 25f, yl = -25f, yh = 25f;
	private static boolean keepParents = true;
	private static boolean clampToBounds = true;
	private static boolean fixedSeedEnabled = false;
	private static long randomSeed = 42L;

	private static int generation = 0;
	private static final List<Double> bestHistory = new ArrayList<>();
	private static final List<Double> meanHistory = new ArrayList<>();
	private static final List<Point3D> bestTrajectory = new ArrayList<>();
	private static final List<GenerationRecord> historyRecords = new ArrayList<>();

	public static boolean isRwSelection() {
		return selectionMode == SelectionMode.ROULETTE_WHEEL;
	}

	public static void setRwSelection(boolean rwSelection) {
		ESControl.selectionMode = rwSelection ? SelectionMode.ROULETTE_WHEEL : SelectionMode.ELITIST;
	}

	public static SelectionMode getSelectionMode() {
		return selectionMode;
	}

	public static void setSelectionMode(SelectionMode selectionMode) {
		if (selectionMode != null) {
			ESControl.selectionMode = selectionMode;
		}
	}

	public static RecombinationMode getRecombinationMode() {
		return recombinationMode;
	}

	public static void setRecombinationMode(RecombinationMode recombinationMode) {
		if (recombinationMode != null) {
			ESControl.recombinationMode = recombinationMode;
		}
	}

	public static AdaptationMode getAdaptationMode() {
		return adaptationMode;
	}

	public static void setAdaptationMode(AdaptationMode adaptationMode) {
		if (adaptationMode != null) {
			ESControl.adaptationMode = adaptationMode;
			if (adaptationMode == AdaptationMode.FIXED) {
				effectiveMutationStrength = mutationStrength;
			}
		}
	}

	public static boolean isAdaptiveMutation() {
		return adaptationMode != AdaptationMode.FIXED;
	}

	public static void setAdaptiveMutation(boolean adaptiveMutation) {
		if (adaptiveMutation) {
			if (adaptationMode == AdaptationMode.FIXED) {
				adaptationMode = AdaptationMode.RECHENBERG_1_5TH;
			}
		} else {
			adaptationMode = AdaptationMode.FIXED;
			effectiveMutationStrength = mutationStrength;
		}
	}

	public static int getPopSize() {
		return popSize;
	}

	public static void setPopSize(int popSize) {
		ESControl.popSize = Math.max(2, popSize);
	}

	public static int getNoParents() {
		return noParents;
	}

	public static void setNoParents(int noParents) {
		ESControl.noParents = Math.max(1, noParents);
	}

	public static float getMutationStrength() {
		return mutationStrength;
	}

	public static void setMutationStrength(float mutationStrength) {
		ESControl.mutationStrength = Math.max(0.01f, mutationStrength);
		ESControl.effectiveMutationStrength = ESControl.mutationStrength;
	}

	public static float getEffectiveMutationStrength() {
		return adaptationMode == AdaptationMode.FIXED ? mutationStrength : effectiveMutationStrength;
	}

	public static boolean isKeepParents() {
		return keepParents;
	}

	public static void setKeepParents(boolean keepParents) {
		ESControl.keepParents = keepParents;
	}

	public static boolean isClampToBounds() {
		return clampToBounds;
	}

	public static void setClampToBounds(boolean clampToBounds) {
		ESControl.clampToBounds = clampToBounds;
	}

	public static boolean isFixedSeedEnabled() {
		return fixedSeedEnabled;
	}

	public static void setFixedSeedEnabled(boolean fixedSeedEnabled) {
		ESControl.fixedSeedEnabled = fixedSeedEnabled;
	}

	public static long getRandomSeed() {
		return randomSeed;
	}

	public static void setRandomSeed(long randomSeed) {
		ESControl.randomSeed = randomSeed;
	}

	public static void setBounds(float[] fa) {
		setBounds(fa[0], fa[1], fa[2], fa[3]);
	}

	public static void setBounds(float xl, float yl, float xh, float yh) {
		ESControl.xl = xl;
		ESControl.xh = xh;
		ESControl.yl = yl;
		ESControl.yh = yh;
	}

	public static int getGeneration() {
		return generation;
	}

	public static State getNextState() {
		return nextState;
	}

	public static boolean isInitialized() {
		return currentPop != null;
	}

	public static Organism getBestOrganism() {
		return currentPop != null ? currentPop.getBestOrganism() : null;
	}

	public static double getMeanFitness() {
		return currentPop != null ? currentPop.getMeanFitness() : Double.NaN;
	}

	public static double getLastSuccessRate() {
		return currentPop != null ? currentPop.getLastSuccessRate() : 0.0;
	}

	public static List<Double> getBestHistory() {
		return Collections.unmodifiableList(bestHistory);
	}

	public static List<Double> getMeanHistory() {
		return Collections.unmodifiableList(meanHistory);
	}

	public static List<Point3D> getBestTrajectory() {
		return Collections.unmodifiableList(bestTrajectory);
	}

	public static List<GenerationRecord> getHistoryRecords() {
		return Collections.unmodifiableList(historyRecords);
	}

	public static void clear() {
		currentPop = null;
		nextState = State.INITIALIZE;
		generation = 0;
		effectiveMutationStrength = mutationStrength;
		bestHistory.clear();
		meanHistory.clear();
		bestTrajectory.clear();
		historyRecords.clear();
	}

	public static void step() {
		switch (nextState) {
		case INITIALIZE:
			if (fixedSeedEnabled) {
				Tools.setSeed(randomSeed);
			} else {
				Tools.resetRandomSeed();
			}
			currentPop = new Population(popSize);
			currentPop.generateRandomOrganisms(xl, yl, xh, yh);
			generation = 1;
			effectiveMutationStrength = mutationStrength;
			bestHistory.clear();
			meanHistory.clear();
			bestTrajectory.clear();
			historyRecords.clear();
			recordHistory();
			nextState = State.SORT;
			break;
		case SORT:
			if (currentPop == null) {
				nextState = State.INITIALIZE;
				step();
				return;
			}
			currentPop.sortOrganisms();
			nextState = State.SELECT;
			break;
		case SELECT:
			if (currentPop == null) {
				nextState = State.INITIALIZE;
				step();
				return;
			}
			switch (selectionMode) {
			case ELITIST:
				currentPop.elitistSelection(noParents);
				break;
			case ROULETTE_WHEEL:
				currentPop.rouletteWheelSelection(noParents);
				break;
			case TOURNAMENT:
				currentPop.tournamentSelection(noParents);
				break;
			}
			nextState = State.REPOPULATE;
			break;
		case REPOPULATE:
			if (currentPop == null) {
				nextState = State.INITIALIZE;
				step();
				return;
			}
			float sigma = getEffectiveMutationStrength();
			currentPop.repopulate(sigma, keepParents, clampToBounds, recombinationMode, xl, yl, xh, yh);
			generation++;
			updateSigma(currentPop.getLastSuccessRate());
			recordHistory();
			nextState = State.SORT;
			break;
		default:
			break;
		}
	}

	private static void updateSigma(double successRate) {
		switch (adaptationMode) {
		case RECHENBERG_1_5TH:
			if (successRate > 0.2) {
				effectiveMutationStrength = Math.min(MAX_ADAPTIVE_SIGMA, effectiveMutationStrength / RECHENBERG_FACTOR);
			} else if (successRate < 0.2) {
				effectiveMutationStrength = Math.max(MIN_ADAPTIVE_SIGMA, effectiveMutationStrength * RECHENBERG_FACTOR);
			}
			break;
		case DECAY:
			effectiveMutationStrength = Math.max(MIN_ADAPTIVE_SIGMA, effectiveMutationStrength * ADAPTIVE_DECAY);
			break;
		case FIXED:
		default:
			effectiveMutationStrength = mutationStrength;
			break;
		}
	}

	/**
	 * Advances the ES engine through one complete generation cycle.
	 */
	public static void stepGeneration() {
		if (nextState == State.INITIALIZE) {
			step(); // INITIALIZE
			step(); // SORT
			return;
		}
		int startGen = generation;
		int guard = 0;
		while (generation == startGen && guard++ < 5) {
			step();
		}
		if (nextState == State.SORT) {
			step(); // leave sorted so rankings are immediately clear
		}
	}

	/**
	 * Re-evaluates all active organisms when the benchmark function changes.
	 */
	public static void recomputeForCurrentFunction() {
		if (currentPop != null) {
			currentPop.recomputeFitness();
			bestHistory.clear();
			meanHistory.clear();
			bestTrajectory.clear();
			historyRecords.clear();
			recordHistory();
		}
	}

	private static void recordHistory() {
		if (currentPop == null) {
			return;
		}
		Organism best = currentPop.getBestOrganism();
		double bestVal = best != null ? best.getZ() : currentPop.getCurrentBestFitness();
		double meanVal = currentPop.getMeanFitness();
		if (Double.isFinite(bestVal) && Double.isFinite(meanVal)) {
			bestHistory.add(bestVal);
			meanHistory.add(meanVal);
			if (best != null) {
				bestTrajectory.add(new Point3D(best.getX(), best.getY(), best.getZ()));
				historyRecords.add(new GenerationRecord(
						generation,
						best.getX(),
						best.getY(),
						best.getZ(),
						meanVal,
						getEffectiveMutationStrength(),
						currentPop.getLastSuccessRate()));
			}
			if (bestHistory.size() > MAX_HISTORY) {
				bestHistory.remove(0);
				meanHistory.remove(0);
				if (!bestTrajectory.isEmpty()) {
					bestTrajectory.remove(0);
				}
				if (!historyRecords.isEmpty()) {
					historyRecords.remove(0);
				}
			}
		}
	}

	/**
	 * Exports recorded per-generation run telemetry to a UTF-8 CSV file.
	 *
	 * @param file destination CSV file
	 * @throws IOException if writing fails
	 */
	public static void exportHistoryCsv(File file) throws IOException {
		try (BufferedWriter writer = new BufferedWriter(
				new OutputStreamWriter(new FileOutputStream(file), StandardCharsets.UTF_8))) {
			writer.write("# Function=" + TestFunctionControl.getType().name()
					+ ", Selection=" + selectionMode.name()
					+ ", Recombination=" + recombinationMode.name()
					+ ", Adaptation=" + adaptationMode.name()
					+ ", PopSize=" + popSize
					+ ", Parents=" + noParents);
			writer.newLine();
			writer.write("generation,best_x,best_y,best_z,mean_z,sigma,success_rate");
			writer.newLine();
			for (GenerationRecord rec : historyRecords) {
				writer.write(String.format(Locale.ROOT,
						"%d,%.6f,%.6f,%.6f,%.6f,%.6f,%.4f",
						rec.generation, rec.bestX, rec.bestY, rec.bestZ,
						rec.meanZ, rec.sigma, rec.successRate));
				writer.newLine();
			}
		}
	}

	public static List<Organism> getCurrentOrganisms() {
		return currentPop != null ? currentPop.getCurrentOrganisms() : Collections.emptyList();
	}

	public static List<Organism> getPrevOrganisms() {
		return currentPop != null ? currentPop.getPrevOrganisms() : Collections.emptyList();
	}

	public static List<Organism> getParents() {
		return currentPop != null ? currentPop.getParents() : Collections.emptyList();
	}

	public static void reset() {
		nextState = State.INITIALIZE;
		step();
	}
}
