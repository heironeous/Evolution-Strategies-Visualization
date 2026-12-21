package ch.eth.chab.modlab.esvis.es;

import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.List;

import ch.eth.chab.modlab.esvis.es.ESControl.RecombinationMode;
import ch.eth.chab.modlab.esvis.es.Organism.PointType;
import ch.eth.chab.modlab.esvis.utils.Tools;

/**
 * Manages the active population, selected parents, archived previous organisms,
 * and evolutionary selection, recombination, and mutation operators.
 */
public class Population {

	private static final int MAX_PREVIOUS_ARCHIVE = 600;
	private static final int TOURNAMENT_SIZE = 3;

	private Organism best = null;
	private final List<Organism> prevOrganisms;
	private final List<Organism> organisms;
	private List<Organism> parents;
	private float[] selectionProbs;
	private final int popSize;
	private double lastSuccessRate = 0.0;

	public Population(int popSize) {
		this.popSize = Math.max(1, popSize);
		this.prevOrganisms = new ArrayList<>(this.popSize);
		this.organisms = new ArrayList<>(this.popSize);
		this.selectionProbs = new float[this.popSize];
		this.parents = new ArrayList<>();
	}

	protected void elitistSelection(int noParents) {
		parents.clear();
		sortOrganisms();
		int count = Math.min(Math.max(1, noParents), organisms.size());
		addAllToParents(organisms.subList(0, count));
		organisms.removeAll(parents);
		updateBestFrom(parents);
	}

	protected void tournamentSelection(int noParents) {
		parents.clear();
		if (organisms.isEmpty()) {
			return;
		}
		List<Organism> pool = new ArrayList<>(organisms);
		int count = Math.min(Math.max(1, noParents), pool.size());
		for (int i = 0; i < count; i++) {
			int k = Math.min(TOURNAMENT_SIZE, pool.size());
			Organism winner = null;
			for (int j = 0; j < k; j++) {
				Organism candidate = pool.get(Tools.nextInt(pool.size()));
				if (winner == null || candidate.compareTo(winner) < 0) {
					winner = candidate;
				}
			}
			if (winner != null) {
				addToParents(winner);
				pool.remove(winner);
			}
		}
		organisms.removeAll(parents);
		updateBestFrom(parents);
	}

	protected void generateRandomOrganisms(float xl, float yl, float xh, float yh) {
		organisms.clear();
		parents.clear();
		prevOrganisms.clear();
		best = null;
		lastSuccessRate = 0.0;
		for (int i = 0; i < popSize; i++) {
			addToCurrent(new Organism(Tools.uniformRandom(xl, xh), Tools.uniformRandom(yl, yh)));
		}
		updateBestFrom(organisms);
	}

	public Organism getBestOrganism() {
		return best;
	}

	public void setBestOrganism(Organism o) {
		if (o != null && (best == null || o.getZ() < best.getZ())) {
			Organism copy = new Organism(o);
			copy.setPointType(PointType.BEST);
			copy.setDefaultTypeColor();
			best = copy;
		}
	}

	public double getLastSuccessRate() {
		return lastSuccessRate;
	}

	private void updateBestFrom(Collection<Organism> list) {
		for (Organism o : list) {
			if (o != null && (best == null || o.getZ() < best.getZ())) {
				Organism copy = new Organism(o);
				copy.setPointType(PointType.BEST);
				copy.setDefaultTypeColor();
				best = copy;
			}
		}
	}

	public double getMeanFitness() {
		List<Organism> all = new ArrayList<>(organisms.size() + parents.size());
		all.addAll(organisms);
		all.addAll(parents);
		if (all.isEmpty()) {
			return Double.NaN;
		}
		double sum = 0.0;
		for (Organism o : all) {
			sum += o.getZ();
		}
		return sum / all.size();
	}

	public double getCurrentBestFitness() {
		Organism currentBest = null;
		for (Organism o : organisms) {
			if (currentBest == null || o.getZ() < currentBest.getZ()) {
				currentBest = o;
			}
		}
		for (Organism o : parents) {
			if (currentBest == null || o.getZ() < currentBest.getZ()) {
				currentBest = o;
			}
		}
		return currentBest != null ? currentBest.getZ() : Double.NaN;
	}

	public void repopulate(float mutStrength, boolean keepParents) {
		repopulate(mutStrength, keepParents, false, RecombinationMode.NONE, 0f, 0f, 0f, 0f);
	}

	public void repopulate(float mutStrength, boolean keepParents, boolean clampToBounds,
			float xl, float yl, float xh, float yh) {
		repopulate(mutStrength, keepParents, clampToBounds, RecombinationMode.NONE, xl, yl, xh, yh);
	}

	public void repopulate(float mutStrength, boolean keepParents, boolean clampToBounds,
			RecombinationMode recombinationMode, float xl, float yl, float xh, float yh) {
		if (parents.isEmpty()) {
			return;
		}
		RecombinationMode mode = recombinationMode != null ? recombinationMode : RecombinationMode.NONE;

		// Archive clones of the previous generation so PointTypes remain isolated
		for (Organism o : organisms) {
			Organism archived = new Organism(o);
			archived.setParentOrigin(null);
			addToPrevious(archived);
		}
		for (Organism p : parents) {
			Organism archived = new Organism(p);
			archived.setParentOrigin(null);
			addToPrevious(archived);
		}
		trimPreviousArchive();

		organisms.clear();

		if (keepParents) {
			for (Organism p : parents) {
				Organism kept = new Organism(p);
				kept.setParentOrigin(null);
				addToCurrent(kept);
			}
		}

		// Precompute global intermediate centroid if needed
		Organism centroid = null;
		if (mode == RecombinationMode.INTERMEDIATE) {
			double sumX = 0.0;
			double sumY = 0.0;
			for (Organism p : parents) {
				sumX += p.getX();
				sumY += p.getY();
			}
			centroid = new Organism(sumX / parents.size(), sumY / parents.size());
		}

		int successfulMutations = 0;
		for (int i = 0; i < popSize; i++) {
			Organism base;
			switch (mode) {
			case INTERMEDIATE:
				base = centroid;
				break;
			case DISCRETE: {
				Organism px = parents.get(Tools.nextInt(parents.size()));
				Organism py = parents.get(Tools.nextInt(parents.size()));
				base = new Organism(px.getX(), py.getY());
				break;
			}
			case NONE:
			default:
				base = parents.get(i % parents.size());
				break;
			}

			double gauss1 = Tools.gaussianRandom(0, mutStrength);
			double gauss2 = Tools.gaussianRandom(0, mutStrength);
			Organism offspring = clampToBounds
					? base.moveOrganismClamped(gauss1, gauss2, xl, yl, xh, yh)
					: base.moveOrganism(gauss1, gauss2);
			if (offspring.getZ() < base.getZ()) {
				successfulMutations++;
			}
			addToCurrent(offspring);
		}

		lastSuccessRate = (double) successfulMutations / popSize;
		parents.clear();
		updateBestFrom(organisms);
	}

	private void trimPreviousArchive() {
		if (prevOrganisms.size() > MAX_PREVIOUS_ARCHIVE) {
			int excess = prevOrganisms.size() - MAX_PREVIOUS_ARCHIVE;
			prevOrganisms.subList(0, excess).clear();
		}
	}

	protected void sortOrganisms() {
		Collections.sort(organisms);
		if (!organisms.isEmpty()) {
			setBestOrganism(organisms.get(0));
		}
	}

	protected void rouletteWheelSelection(int noParents) {
		parents = new ArrayList<>();
		if (organisms.isEmpty()) {
			return;
		}
		if (selectionProbs.length < organisms.size()) {
			selectionProbs = new float[organisms.size()];
		}
		double minZ = Double.POSITIVE_INFINITY;
		for (Organism o : organisms) {
			if (o.getZ() < minZ) {
				minZ = o.getZ();
			}
		}
		double offset = minZ <= 0.0 ? (-minZ + 1e-6) : 0.0;
		double sum = 0.0;
		for (Organism o : organisms) {
			sum += 1.0 / (o.getZ() + offset);
		}
		int i = 0;
		for (Organism o : organisms) {
			selectionProbs[i] = (float) ((1.0 / (o.getZ() + offset)) / sum);
			if (i != 0) {
				selectionProbs[i] += selectionProbs[i - 1];
			}
			i++;
		}

		int count = Math.min(Math.max(1, noParents), organisms.size());
		for (i = 0; i < count; i++) {
			float nextI = (float) Tools.uniformRandom();
			for (int j = 0; j < organisms.size(); j++) {
				if (selectionProbs[j] == -1f) {
					continue;
				}
				if (nextI <= selectionProbs[j] || j == organisms.size() - 1) {
					addToParents(organisms.get(j));
					selectionProbs[j] = -1f;
					break;
				}
			}
		}
		organisms.removeAll(parents);
		updateBestFrom(parents);
	}

	/**
	 * Re-evaluates all active organisms against the currently selected test function.
	 */
	protected void recomputeFitness() {
		best = null;
		for (Organism o : organisms) {
			o.recomputeZ();
		}
		for (Organism o : parents) {
			o.recomputeZ();
		}
		for (Organism o : prevOrganisms) {
			o.recomputeZ();
		}
		updateBestFrom(organisms);
		updateBestFrom(parents);
	}

	private void addAllToParents(Collection<? extends Organism> lst) {
		for (Organism o : lst) {
			addToParents(o);
		}
	}

	private void addToCurrent(Organism o) {
		o.setPointType(PointType.CURRENT);
		organisms.add(o);
	}

	private void addToParents(Organism o) {
		o.setPointType(PointType.PARENT);
		parents.add(o);
	}

	private void addToPrevious(Organism o) {
		o.setPointType(PointType.PREVIOUS);
		prevOrganisms.add(o);
	}

	protected List<Organism> getCurrentOrganisms() {
		return organisms;
	}

	protected List<Organism> getPrevOrganisms() {
		return prevOrganisms;
	}

	protected List<Organism> getParents() {
		return parents;
	}
}
