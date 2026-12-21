package ch.eth.chab.modlab.esvis.es;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.awt.Color;
import java.io.File;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import ch.eth.chab.modlab.esvis.es.ESControl.AdaptationMode;
import ch.eth.chab.modlab.esvis.es.ESControl.RecombinationMode;
import ch.eth.chab.modlab.esvis.es.ESControl.SelectionMode;
import ch.eth.chab.modlab.esvis.es.Organism.PointType;
import ch.eth.chab.modlab.esvis.function.TestFunctionControl;
import ch.eth.chab.modlab.esvis.function.TestFunctionControl.TestFunctionType;

class ESControlAndPopulationTest {

	@BeforeEach
	void setUp() {
		TestFunctionControl.setType(TestFunctionType.Sphere);
		ESControl.clear();
		ESControl.setPopSize(20);
		ESControl.setNoParents(3);
		ESControl.setMutationStrength(1.0f);
		ESControl.setKeepParents(true);
		ESControl.setAdaptationMode(AdaptationMode.DECAY);
		ESControl.setRecombinationMode(RecombinationMode.NONE);
		ESControl.setFixedSeedEnabled(false);
		ESControl.setClampToBounds(true);
		ESControl.setSelectionMode(SelectionMode.ELITIST);
		ESControl.setBounds(-10f, -10f, 10f, 10f);
	}

	@AfterEach
	void tearDown() {
		ESControl.clear();
		ESControl.setPopSize(100);
		ESControl.setNoParents(5);
		ESControl.setMutationStrength(2.5f);
		ESControl.setKeepParents(true);
		ESControl.setAdaptationMode(AdaptationMode.RECHENBERG_1_5TH);
		ESControl.setRecombinationMode(RecombinationMode.INTERMEDIATE);
		ESControl.setFixedSeedEnabled(false);
		ESControl.setClampToBounds(true);
		ESControl.setSelectionMode(SelectionMode.ELITIST);
		TestFunctionControl.setType(TestFunctionType.Griewangk);
	}

	@Test
	void organismOrderingAndColors() {
		Organism closer = new Organism(1.0, 0.0);
		Organism farther = new Organism(3.0, 4.0);
		assertTrue(closer.compareTo(farther) < 0);
		assertTrue(farther.compareTo(closer) > 0);
		assertEquals(0, closer.compareTo(new Organism(0.0, 1.0)));

		closer.setPointType(PointType.CURRENT);
		assertEquals(Color.BLACK, closer.getOrganismColor());
		closer.setPointType(PointType.PARENT);
		assertEquals(Color.PINK, closer.getOrganismColor());
		closer.setPointType(PointType.PREVIOUS);
		assertEquals(Color.GRAY, closer.getOrganismColor());
		closer.setPointType(PointType.BEST);
		assertEquals(Organism.BEST_COLOR, closer.getOrganismColor());

		Organism moved = closer.moveOrganism(2.0, 4.0);
		assertEquals(3.0, moved.getX(), 1e-6);
		assertEquals(4.0, moved.getY(), 1e-6);
		assertEquals(25.0, moved.getZ(), 1e-6);

		Organism clamped = closer.moveOrganismClamped(100.0, -100.0, -10.0, -10.0, 10.0, 10.0);
		assertEquals(10.0, clamped.getX(), 1e-6);
		assertEquals(-10.0, clamped.getY(), 1e-6);
	}

	@Test
	void elitistLifecycleProgressesThroughStatesAndPreservesPointTypes() {
		// INITIALIZE
		ESControl.step();
		assertEquals(1, ESControl.getGeneration());
		assertEquals(20, ESControl.getCurrentOrganisms().size());
		assertTrue(ESControl.getParents().isEmpty());

		// SORT
		ESControl.step();
		List<Organism> sorted = ESControl.getCurrentOrganisms();
		for (int i = 1; i < sorted.size(); i++) {
			assertTrue(sorted.get(i - 1).getZ() <= sorted.get(i).getZ());
		}

		// SELECT (elitist)
		ESControl.step();
		assertEquals(3, ESControl.getParents().size());
		assertEquals(17, ESControl.getCurrentOrganisms().size());

		// REPOPULATE (keepParents = true -> 3 cloned parents + 20 offspring)
		ESControl.step();
		assertEquals(2, ESControl.getGeneration());
		assertEquals(23, ESControl.getCurrentOrganisms().size());
		assertTrue(ESControl.getParents().isEmpty());
		assertFalse(ESControl.getPrevOrganisms().isEmpty());

		// Ensure PointTypes were NOT aliased/mutated across lists
		for (Organism prev : ESControl.getPrevOrganisms()) {
			assertEquals(PointType.PREVIOUS, prev.getPointType());
		}
		for (Organism cur : ESControl.getCurrentOrganisms()) {
			assertEquals(PointType.CURRENT, cur.getPointType());
			assertTrue(cur.getX() >= -10.0 && cur.getX() <= 10.0);
			assertTrue(cur.getY() >= -10.0 && cur.getY() <= 10.0);
		}
	}

	@Test
	void rouletteWheelAndTournamentSelectionWorkSafely() {
		Population pop = new Population(10);
		pop.generateRandomOrganisms(-5f, -5f, 5f, 5f);
		// Include an organism right at (0, 0) where Sphere evaluates to 0.0
		pop.getCurrentOrganisms().set(0, new Organism(0.0, 0.0));
		pop.rouletteWheelSelection(3);
		assertEquals(3, pop.getParents().size());

		Population pop2 = new Population(10);
		pop2.generateRandomOrganisms(-5f, -5f, 5f, 5f);
		pop2.tournamentSelection(4);
		assertEquals(4, pop2.getParents().size());
	}

	@Test
	void stepGenerationTracksHistoryDecaysSigmaAndConvergesOnSphere() {
		ESControl.setPopSize(40);
		ESControl.setNoParents(5);
		ESControl.setMutationStrength(2.0f);

		float initialSigma = ESControl.getEffectiveMutationStrength();
		for (int i = 0; i < 15; i++) {
			ESControl.stepGeneration();
		}

		assertEquals(15, ESControl.getGeneration());
		assertEquals(15, ESControl.getBestHistory().size());
		assertEquals(15, ESControl.getMeanHistory().size());
		assertTrue(ESControl.getEffectiveMutationStrength() < initialSigma);

		Organism best = ESControl.getBestOrganism();
		assertNotNull(best);
		assertTrue(best.getZ() <= ESControl.getBestHistory().get(0));
		assertTrue(best.getZ() < 1.0, "Expected Sphere best fitness < 1.0 after 15 generations, got " + best.getZ());
	}

	@Test
	void populationBestOrganismResetAndRecompute() {
		Population pop = new Population(5);
		Organism o1 = new Organism(3.0, 4.0); // z = 25
		Organism o2 = new Organism(1.0, 1.0); // z = 2
		pop.setBestOrganism(o1);
		assertEquals(25.0, pop.getBestOrganism().getZ(), 1e-6);
		pop.setBestOrganism(o2);
		assertEquals(2.0, pop.getBestOrganism().getZ(), 1e-6);

		ESControl.step();
		ESControl.step();
		ESControl.reset();
		assertNotNull(ESControl.getCurrentOrganisms());
		assertEquals(20, ESControl.getCurrentOrganisms().size());

		TestFunctionControl.setType(TestFunctionType.Rastrigin);
		ESControl.recomputeForCurrentFunction();
		assertNotNull(ESControl.getBestOrganism());
	}

	@Test
	void fixedSeedProducesReproducibleRunsAndExportsCsv(@TempDir Path tempDir) throws Exception {
		ESControl.setFixedSeedEnabled(true);
		ESControl.setRandomSeed(12345L);
		ESControl.setRecombinationMode(RecombinationMode.INTERMEDIATE);
		ESControl.setAdaptationMode(AdaptationMode.RECHENBERG_1_5TH);

		for (int i = 0; i < 8; i++) {
			ESControl.stepGeneration();
		}
		Organism run1Best = ESControl.getBestOrganism();
		assertFalse(ESControl.getBestTrajectory().isEmpty());
		assertEquals(8, ESControl.getHistoryRecords().size());

		File csvFile = tempDir.resolve("run.csv").toFile();
		ESControl.exportHistoryCsv(csvFile);
		List<String> lines = Files.readAllLines(csvFile.toPath());
		assertTrue(lines.size() >= 10); // comment + header + 8 generations
		assertTrue(lines.get(1).startsWith("generation,best_x,best_y,best_z"));

		// Repeat with same seed and verify identical result
		ESControl.clear();
		for (int i = 0; i < 8; i++) {
			ESControl.stepGeneration();
		}
		Organism run2Best = ESControl.getBestOrganism();
		assertEquals(run1Best.getX(), run2Best.getX(), 1e-9);
		assertEquals(run1Best.getY(), run2Best.getY(), 1e-9);
		assertEquals(run1Best.getZ(), run2Best.getZ(), 1e-9);
	}

	@Test
	void discreteRecombinationTracksParentOrigins() {
		ESControl.setRecombinationMode(RecombinationMode.DISCRETE);
		ESControl.setKeepParents(false);
		ESControl.stepGeneration();
		ESControl.stepGeneration();

		long withOrigin = ESControl.getCurrentOrganisms().stream()
				.filter(o -> o.getParentOrigin() != null)
				.count();
		assertEquals(ESControl.getCurrentOrganisms().size(), withOrigin);
	}
}
