package ch.eth.chab.modlab.esvis.gui;

import java.awt.BorderLayout;
import java.awt.Color;
import java.awt.Component;
import java.awt.Dimension;
import java.awt.FlowLayout;
import java.awt.Font;
import java.awt.Graphics;
import java.awt.Graphics2D;
import java.awt.GridBagConstraints;
import java.awt.GridBagLayout;
import java.awt.GridLayout;
import java.awt.Insets;
import java.awt.KeyboardFocusManager;
import java.awt.RenderingHints;
import java.awt.event.ActionEvent;
import java.awt.event.ActionListener;
import java.awt.event.KeyEvent;
import java.io.File;
import java.util.ArrayList;
import java.util.Hashtable;
import java.util.List;

import javax.swing.AbstractAction;
import javax.swing.BorderFactory;
import javax.swing.Box;
import javax.swing.BoxLayout;
import javax.swing.ButtonGroup;
import javax.swing.DefaultListCellRenderer;
import javax.swing.DefaultListModel;
import javax.swing.Icon;
import javax.swing.JButton;
import javax.swing.JCheckBox;
import javax.swing.JComboBox;
import javax.swing.JComponent;
import javax.swing.JFileChooser;
import javax.swing.JFrame;
import javax.swing.JLabel;
import javax.swing.JList;
import javax.swing.JOptionPane;
import javax.swing.JPanel;
import javax.swing.JRadioButton;
import javax.swing.JScrollPane;
import javax.swing.JSlider;
import javax.swing.JSpinner;
import javax.swing.JToggleButton;
import javax.swing.JToolBar;
import javax.swing.JViewport;
import javax.swing.KeyStroke;
import javax.swing.SpinnerNumberModel;
import javax.swing.SwingConstants;
import javax.swing.Timer;
import javax.swing.border.EmptyBorder;
import javax.swing.border.EtchedBorder;
import javax.swing.event.ListSelectionEvent;
import javax.swing.event.ListSelectionListener;
import javax.swing.filechooser.FileNameExtensionFilter;
import javax.swing.text.JTextComponent;

import ch.eth.chab.modlab.esvis.control.Control;
import ch.eth.chab.modlab.esvis.es.ESControl;
import ch.eth.chab.modlab.esvis.es.ESControl.AdaptationMode;
import ch.eth.chab.modlab.esvis.es.ESControl.RecombinationMode;
import ch.eth.chab.modlab.esvis.es.ESControl.SelectionMode;
import ch.eth.chab.modlab.esvis.es.Organism;
import ch.eth.chab.modlab.esvis.es.Organism.PointType;
import ch.eth.chab.modlab.esvis.function.TestFunctionControl;
import ch.eth.chab.modlab.esvis.function.TestFunctionControl.TestFunctionType;
import net.ericaro.surfaceplotter.DefaultSurfaceModel;
import net.ericaro.surfaceplotter.JSurfacePanel;
import net.ericaro.surfaceplotter.Mapper;
import net.ericaro.surfaceplotter.beans.JGridBagScrollPane;
import net.ericaro.surfaceplotter.point.Point3D;
import net.ericaro.surfaceplotter.surface.JSurface;
import net.ericaro.surfaceplotter.surface.SurfaceModel.PlotType;
import net.ericaro.surfaceplotter.surface.VerticalConfigurationPanel;

/**
 * Manages the Swing user interface for Evolution Strategies Visualization,
 * including 3D/2D plot modes, playback controls, keyboard shortcuts, ES hyperparameters,
 * visual overlays, live telemetry, log/linear convergence chart, and PNG/SVG/CSV export.
 */
public class GUIControl {

	private static enum SpeedPreset {
		SLOW("Slow (600 ms)", 600),
		NORMAL("Normal (250 ms)", 250),
		FAST("Fast (80 ms)", 80);

		final String label;
		final int delayMs;

		SpeedPreset(String label, int delayMs) {
			this.label = label;
			this.delayMs = delayMs;
		}

		@Override
		public String toString() {
			return label;
		}
	}

	private static enum ViewPreset {
		SURFACE_3D("3D Surface", PlotType.SURFACE),
		WIREFRAME_3D("3D Wireframe", PlotType.WIREFRAME),
		CONTOUR_2D("2D Contour", PlotType.CONTOUR),
		DENSITY_2D("2D Density", PlotType.DENSITY);

		final String label;
		final PlotType plotType;

		ViewPreset(String label, PlotType plotType) {
			this.label = label;
			this.plotType = plotType;
		}

		@Override
		public String toString() {
			return label;
		}
	}

	public static final int MAX_BOUND = 150;
	public static final int MAX_DETAIL = 150;
	public static final int MIN_BOUND = 1;
	public static final int MIN_DETAIL = 2;

	private static JFrame mainFrame;
	private static JSurfacePanel plotPanel;
	private static DefaultSurfaceModel surfaceModel;

	// Toolbar & overlay strip controls
	private static JButton resetButton;
	private static JToggleButton playButton;
	private static JComboBox<SpeedPreset> speedCombo;
	private static JButton stepGenButton;
	private static JButton stepButton;
	private static JButton clearButton;
	private static JComboBox<ViewPreset> viewCombo;
	private static JButton resetCamButton;
	private static JToggleButton plotOptionsToggle;
	private static JButton exportPngButton;
	private static JButton exportSvgButton;
	private static JButton exportCsvButton;
	private static JCheckBox showPreviousCheck;
	private static JCheckBox showTrajectoryCheck;
	private static JCheckBox showOptimumCheck;
	private static JCheckBox showLineageCheck;
	private static JCheckBox showCoordsCheck;
	private static Timer autoRunTimer;

	// Left population panel
	private static JList<Organism> populationList;
	private static DefaultListModel<Organism> popListModel;
	private static JLabel populationCountLabel;

	// Right ES parameters & telemetry panel
	private static JSpinner popSizeSpinner;
	private static JSpinner parentsSpinner;
	private static JSpinner mutationSpinner;
	private static JComboBox<SelectionMode> selectionCombo;
	private static JComboBox<RecombinationMode> recombinationCombo;
	private static JComboBox<AdaptationMode> adaptationCombo;
	private static JCheckBox keepParentsCheck;
	private static JCheckBox clampBoundsCheck;
	private static JCheckBox fixedSeedCheck;
	private static JSpinner seedSpinner;
	private static JLabel generationLabel;
	private static JLabel phaseLabel;
	private static JLabel sigmaLabel;
	private static JLabel successRateLabel;
	private static JLabel bestFitnessLabel;
	private static JLabel bestCoordsLabel;
	private static JLabel meanFitnessLabel;
	private static JCheckBox logScaleCheck;
	private static FitnessChartPanel fitnessChartPanel;

	// Bottom panel
	private static JSlider detailSlider;
	private static JSlider boundsSlider;
	private static JLabel detailValueLabel;
	private static JLabel boundsValueLabel;
	private static JLabel formulaLabel;
	private static boolean suppressSliderEvents = false;

	private static ArrayList<Organism> shownOrganisms;

	/**
	 * Initializes and displays the main application window.
	 */
	public static void initializeGUI() {
		shownOrganisms = new ArrayList<>();
		mainFrame = new JFrame("Evolutionary Strategies Visualizer");
		mainFrame.setLayout(new BorderLayout(4, 4));

		initializeCenterPanel();
		initializeTopBars();
		initializeLeftPanel();
		initializeRightPanel();
		initializeBottomPanel();
		initializeAutoRunTimer();
		initializeKeyboardShortcuts();

		mainFrame.setPreferredSize(new Dimension(1280, 840));
		mainFrame.setMinimumSize(new Dimension(980, 680));
		mainFrame.setDefaultCloseOperation(JFrame.EXIT_ON_CLOSE);
		mainFrame.pack();
		mainFrame.setLocationRelativeTo(null);
		mainFrame.setVisible(true);

		replotSurface();
	}

	private static void initializeAutoRunTimer() {
		autoRunTimer = new Timer(SpeedPreset.NORMAL.delayMs, e -> Control.stepGeneration());
	}

	private static void initializeKeyboardShortcuts() {
		JComponent root = mainFrame.getRootPane();
		bindShortcut(root, KeyStroke.getKeyStroke(KeyEvent.VK_SPACE, 0), "togglePlay", () -> playButton.doClick());
		bindShortcut(root, KeyStroke.getKeyStroke(KeyEvent.VK_RIGHT, 0), "stepGen", () -> stepGenButton.doClick());
		bindShortcut(root, KeyStroke.getKeyStroke(KeyEvent.VK_S, 0), "stepPhase", () -> stepButton.doClick());
		bindShortcut(root, KeyStroke.getKeyStroke(KeyEvent.VK_R, 0), "resetPop", () -> resetButton.doClick());
	}

	@SuppressWarnings("serial")
	private static void bindShortcut(JComponent root, KeyStroke ks, String actionKey, Runnable action) {
		root.getInputMap(JComponent.WHEN_IN_FOCUSED_WINDOW).put(ks, actionKey);
		root.getActionMap().put(actionKey, new AbstractAction() {
			@Override
			public void actionPerformed(ActionEvent e) {
				Component focusOwner = KeyboardFocusManager.getCurrentKeyboardFocusManager().getFocusOwner();
				if (focusOwner instanceof JTextComponent) {
					return;
				}
				action.run();
			}
		});
	}

	private static void initializeCenterPanel() {
		plotPanel = new JSurfacePanel();
		plotPanel.setBackground(Color.WHITE);
		surfaceModel = new DefaultSurfaceModel();
		plotPanel.setModel(surfaceModel);
		surfaceModel.setMapper(new Mapper() {
			@Override
			public float f1(float x, float y) {
				return TestFunctionControl.compute(x, y);
			}

			@Override
			public float f2(float x, float y) {
				return Float.NaN;
			}
		});

		plotPanel.setTitleText(TestFunctionControl.getType().toString());

		// Hide dual-function radio buttons in the surface configuration panel
		VerticalConfigurationPanel vcp = (VerticalConfigurationPanel) ((JViewport) ((JGridBagScrollPane) plotPanel.getComponent(2)).getComponent(0)).getComponent(0);
		vcp.getComponent(21).setVisible(false);
		((JRadioButton) vcp.getComponent(22)).setVisible(false);
		((JRadioButton) vcp.getComponent(23)).setVisible(false);
		((JRadioButton) vcp.getComponent(24)).setVisible(false);

		int initialBound = TestFunctionControl.getType().getRecommendedBound();
		surfaceModel.setXMin(-initialBound);
		surfaceModel.setXMax(initialBound);
		surfaceModel.setYMin(-initialBound);
		surfaceModel.setYMax(initialBound);

		surfaceModel.setPlotFunction12(true, false);
		surfaceModel.setMesh(false);
		surfaceModel.setBoxed(true);
		surfaceModel.setDisplayXY(true);
		surfaceModel.setDisplayZ(true);
		surfaceModel.setDisplayGrids(true);
		plotPanel.setConfigurationVisible(false);

		mainFrame.add(plotPanel, BorderLayout.CENTER);
	}

	private static void initializeTopBars() {
		JPanel northContainer = new JPanel(new BorderLayout());

		JToolBar buttonToolbar = new JToolBar("Population Control");
		buttonToolbar.setFloatable(false);

		resetButton = new JButton("Initialize");
		resetButton.setToolTipText("Create a fresh random population (shortcut: R)");

		playButton = new JToggleButton("Play");
		playButton.setToolTipText("Continuously advance generations (shortcut: Space)");

		speedCombo = new JComboBox<>(SpeedPreset.values());
		speedCombo.setSelectedItem(SpeedPreset.NORMAL);
		speedCombo.setMaximumSize(new Dimension(130, 28));
		speedCombo.setToolTipText("Auto-play step interval");
		speedCombo.addActionListener(e -> {
			SpeedPreset preset = (SpeedPreset) speedCombo.getSelectedItem();
			if (preset != null && autoRunTimer != null) {
				autoRunTimer.setDelay(preset.delayMs);
			}
		});

		stepGenButton = new JButton("Step Gen");
		stepGenButton.setToolTipText("Run one complete generation (shortcut: Right Arrow)");

		stepButton = new JButton("Step Phase");
		stepButton.setToolTipText("Advance a single ES phase (shortcut: S)");

		clearButton = new JButton("Clear");
		clearButton.setToolTipText("Clear all organisms and reset the ES engine");

		viewCombo = new JComboBox<>(ViewPreset.values());
		viewCombo.setSelectedItem(ViewPreset.SURFACE_3D);
		viewCombo.setMaximumSize(new Dimension(120, 28));
		viewCombo.setToolTipText("Switch between 3D Surface, 3D Wireframe, 2D Contour, and 2D Density views");
		viewCombo.addActionListener(e -> {
			ViewPreset preset = (ViewPreset) viewCombo.getSelectedItem();
			if (preset != null) {
				surfaceModel.setPlotType(preset.plotType);
				plotPanel.repaint();
			}
		});

		resetCamButton = new JButton("Reset Cam");
		resetCamButton.setToolTipText("Reset 3D camera rotation, elevation, zoom, and pan");

		plotOptionsToggle = new JToggleButton("Plot Options");
		plotOptionsToggle.setToolTipText("Toggle the 3D surface rendering options sidebar (shortcut: F2)");

		exportPngButton = new JButton("PNG");
		exportPngButton.setToolTipText("Export the current plot and organisms as a PNG image");

		exportSvgButton = new JButton("SVG");
		exportSvgButton.setToolTipText("Export the current plot and organisms as an SVG vector graphic");

		exportCsvButton = new JButton("CSV");
		exportCsvButton.setToolTipText("Export per-generation convergence telemetry to CSV");

		resetButton.addActionListener(buttonsListener);
		playButton.addActionListener(buttonsListener);
		stepGenButton.addActionListener(buttonsListener);
		stepButton.addActionListener(buttonsListener);
		clearButton.addActionListener(buttonsListener);
		resetCamButton.addActionListener(buttonsListener);
		plotOptionsToggle.addActionListener(buttonsListener);
		exportPngButton.addActionListener(buttonsListener);
		exportSvgButton.addActionListener(buttonsListener);
		exportCsvButton.addActionListener(buttonsListener);

		buttonToolbar.add(resetButton);
		buttonToolbar.add(Box.createHorizontalStrut(4));
		buttonToolbar.add(playButton);
		buttonToolbar.add(Box.createHorizontalStrut(4));
		buttonToolbar.add(speedCombo);
		buttonToolbar.add(Box.createHorizontalStrut(4));
		buttonToolbar.add(stepGenButton);
		buttonToolbar.add(stepButton);
		buttonToolbar.add(clearButton);
		buttonToolbar.addSeparator();
		buttonToolbar.add(new JLabel(" View: "));
		buttonToolbar.add(viewCombo);
		buttonToolbar.add(Box.createHorizontalStrut(4));
		buttonToolbar.add(resetCamButton);
		buttonToolbar.add(plotOptionsToggle);
		buttonToolbar.addSeparator();
		buttonToolbar.add(new JLabel(" Export: "));
		buttonToolbar.add(exportPngButton);
		buttonToolbar.add(exportSvgButton);
		buttonToolbar.add(exportCsvButton);

		// Secondary overlay & shortcut bar
		JPanel overlayBar = new JPanel(new BorderLayout());
		overlayBar.setBorder(BorderFactory.createMatteBorder(0, 0, 1, 0, new Color(210, 214, 220)));

		JPanel overlayChecks = new JPanel(new FlowLayout(FlowLayout.LEFT, 8, 2));
		overlayChecks.add(new JLabel("<html><b>Overlays:</b></html>"));
		showPreviousCheck = new JCheckBox("Previous Gen", true);
		showTrajectoryCheck = new JCheckBox("Best Path", true);
		showOptimumCheck = new JCheckBox("Global Optimum", true);
		showLineageCheck = new JCheckBox("Parent→Child Lineage", false);
		showCoordsCheck = new JCheckBox("Coordinates", false);

		showPreviousCheck.addActionListener(buttonsListener);
		showTrajectoryCheck.addActionListener(buttonsListener);
		showOptimumCheck.addActionListener(buttonsListener);
		showLineageCheck.addActionListener(buttonsListener);
		showCoordsCheck.addActionListener(buttonsListener);

		overlayChecks.add(showPreviousCheck);
		overlayChecks.add(showTrajectoryCheck);
		overlayChecks.add(showOptimumCheck);
		overlayChecks.add(showLineageCheck);
		overlayChecks.add(showCoordsCheck);

		JLabel shortcutHint = new JLabel("Keys: [Space] Play/Pause  [→] Step Gen  [S] Phase  [R] Reset  [F2] Options  ");
		shortcutHint.setForeground(new Color(100, 110, 125));
		shortcutHint.setFont(shortcutHint.getFont().deriveFont(Font.PLAIN, 10.5f));

		overlayBar.add(overlayChecks, BorderLayout.WEST);
		overlayBar.add(shortcutHint, BorderLayout.EAST);

		northContainer.add(buttonToolbar, BorderLayout.NORTH);
		northContainer.add(overlayBar, BorderLayout.SOUTH);
		mainFrame.add(northContainer, BorderLayout.NORTH);
	}

	private static void initializeLeftPanel() {
		JPanel populationPanel = new JPanel(new BorderLayout(0, 4));
		populationPanel.setPreferredSize(new Dimension(240, 600));
		populationPanel.setBorder(BorderFactory.createEtchedBorder(EtchedBorder.LOWERED));

		JPanel headerPanel = new JPanel(new BorderLayout());
		JLabel populationPLabel = new JLabel("<html><b>Population Inspector</b></html>", SwingConstants.CENTER);
		populationPLabel.setBorder(new EmptyBorder(6, 4, 2, 4));
		populationCountLabel = new JLabel("0 organisms", SwingConstants.CENTER);
		populationCountLabel.setForeground(Color.DARK_GRAY);
		populationCountLabel.setBorder(new EmptyBorder(0, 4, 4, 4));

		JPanel legendPanel = new JPanel(new FlowLayout(FlowLayout.CENTER, 6, 2));
		legendPanel.setBorder(BorderFactory.createMatteBorder(1, 0, 1, 0, new Color(215, 215, 215)));
		legendPanel.add(makeLegendLabel(new Color(255, 210, 0), "Opt"));
		legendPanel.add(makeLegendLabel(Organism.BEST_COLOR, "Best"));
		legendPanel.add(makeLegendLabel(Color.PINK, "Parent"));
		legendPanel.add(makeLegendLabel(Color.BLACK, "Cur"));
		legendPanel.add(makeLegendLabel(Color.GRAY, "Prev"));

		headerPanel.add(populationPLabel, BorderLayout.NORTH);
		headerPanel.add(populationCountLabel, BorderLayout.CENTER);
		headerPanel.add(legendPanel, BorderLayout.SOUTH);

		popListModel = new DefaultListModel<>();
		populationList = new JList<>(popListModel);
		populationList.setFont(new Font(Font.MONOSPACED, Font.PLAIN, 11));
		populationList.setCellRenderer(new OrganismListCellRenderer());
		populationList.addListSelectionListener(new PopulationPanelSelectionListener());

		JScrollPane populationScrollPane = new JScrollPane(populationList);

		populationPanel.add(headerPanel, BorderLayout.NORTH);
		populationPanel.add(populationScrollPane, BorderLayout.CENTER);
		mainFrame.add(populationPanel, BorderLayout.WEST);
	}

	private static void initializeRightPanel() {
		JPanel rightContent = new JPanel();
		rightContent.setLayout(new BoxLayout(rightContent, BoxLayout.Y_AXIS));
		rightContent.setBorder(new EmptyBorder(4, 4, 4, 4));

		// --- ES Parameters ---
		JPanel paramsPanel = new JPanel(new GridBagLayout());
		paramsPanel.setBorder(BorderFactory.createTitledBorder("ES Parameters"));
		GridBagConstraints c = new GridBagConstraints();
		c.insets = new Insets(2, 4, 2, 4);
		c.fill = GridBagConstraints.HORIZONTAL;

		popSizeSpinner = new JSpinner(new SpinnerNumberModel(ESControl.getPopSize(), 5, 1000, 10));
		popSizeSpinner.addChangeListener(e -> ESControl.setPopSize((Integer) popSizeSpinner.getValue()));

		parentsSpinner = new JSpinner(new SpinnerNumberModel(ESControl.getNoParents(), 1, 100, 1));
		parentsSpinner.addChangeListener(e -> ESControl.setNoParents((Integer) parentsSpinner.getValue()));

		mutationSpinner = new JSpinner(new SpinnerNumberModel((double) ESControl.getMutationStrength(), 0.05, 50.0, 0.25));
		mutationSpinner.addChangeListener(e -> {
			ESControl.setMutationStrength(((Number) mutationSpinner.getValue()).floatValue());
			refreshTelemetry();
		});

		selectionCombo = new JComboBox<>(SelectionMode.values());
		selectionCombo.setSelectedItem(ESControl.getSelectionMode());
		selectionCombo.addActionListener(e -> ESControl.setSelectionMode((SelectionMode) selectionCombo.getSelectedItem()));

		recombinationCombo = new JComboBox<>(RecombinationMode.values());
		recombinationCombo.setSelectedItem(ESControl.getRecombinationMode());
		recombinationCombo.addActionListener(e -> ESControl.setRecombinationMode((RecombinationMode) recombinationCombo.getSelectedItem()));

		adaptationCombo = new JComboBox<>(AdaptationMode.values());
		adaptationCombo.setSelectedItem(ESControl.getAdaptationMode());
		adaptationCombo.setToolTipText("Rechenberg 1/5th Rule increases σ when >20% of mutations improve and shrinks σ otherwise");
		adaptationCombo.addActionListener(e -> {
			ESControl.setAdaptationMode((AdaptationMode) adaptationCombo.getSelectedItem());
			refreshTelemetry();
		});

		keepParentsCheck = new JCheckBox("Keep Parents (μ + λ)", ESControl.isKeepParents());
		keepParentsCheck.addActionListener(e -> ESControl.setKeepParents(keepParentsCheck.isSelected()));

		clampBoundsCheck = new JCheckBox("Clamp Offspring to Bounds", ESControl.isClampToBounds());
		clampBoundsCheck.addActionListener(e -> ESControl.setClampToBounds(clampBoundsCheck.isSelected()));

		fixedSeedCheck = new JCheckBox("Fixed Seed:", ESControl.isFixedSeedEnabled());
		fixedSeedCheck.setToolTipText("Use a fixed random seed for reproducible comparisons across settings");
		seedSpinner = new JSpinner(new SpinnerNumberModel((int) ESControl.getRandomSeed(), 0, 999999, 1));
		seedSpinner.setEnabled(ESControl.isFixedSeedEnabled());
		fixedSeedCheck.addActionListener(e -> {
			boolean enabled = fixedSeedCheck.isSelected();
			ESControl.setFixedSeedEnabled(enabled);
			seedSpinner.setEnabled(enabled);
		});
		seedSpinner.addChangeListener(e -> ESControl.setRandomSeed(((Number) seedSpinner.getValue()).longValue()));

		addFormRow(paramsPanel, c, 0, "Population (λ):", popSizeSpinner);
		addFormRow(paramsPanel, c, 1, "Parents (μ):", parentsSpinner);
		addFormRow(paramsPanel, c, 2, "Initial σ:", mutationSpinner);
		addFormRow(paramsPanel, c, 3, "Selection:", selectionCombo);
		addFormRow(paramsPanel, c, 4, "Recomb.:", recombinationCombo);
		addFormRow(paramsPanel, c, 5, "σ Control:", adaptationCombo);

		c.gridx = 0;
		c.gridwidth = 2;
		c.weightx = 1.0;
		c.gridy = 6;
		paramsPanel.add(keepParentsCheck, c);
		c.gridy = 7;
		paramsPanel.add(clampBoundsCheck, c);

		c.gridy = 8;
		c.gridwidth = 1;
		c.gridx = 0;
		c.weightx = 0.0;
		paramsPanel.add(fixedSeedCheck, c);
		c.gridx = 1;
		c.weightx = 1.0;
		paramsPanel.add(seedSpinner, c);
		paramsPanel.setMaximumSize(new Dimension(Integer.MAX_VALUE, 285));

		// --- Live Telemetry ---
		JPanel statsPanel = new JPanel(new GridBagLayout());
		statsPanel.setBorder(BorderFactory.createTitledBorder("Live Telemetry"));
		GridBagConstraints sc = new GridBagConstraints();
		sc.insets = new Insets(2, 6, 2, 6);
		sc.fill = GridBagConstraints.HORIZONTAL;

		generationLabel = new JLabel("0");
		phaseLabel = new JLabel("INITIALIZE");
		sigmaLabel = new JLabel(String.format("%.3f", ESControl.getEffectiveMutationStrength()));
		successRateLabel = new JLabel("—");
		bestFitnessLabel = new JLabel("—");
		bestFitnessLabel.setForeground(new Color(0, 130, 50));
		bestFitnessLabel.setFont(bestFitnessLabel.getFont().deriveFont(Font.BOLD));
		bestCoordsLabel = new JLabel("—");
		meanFitnessLabel = new JLabel("—");

		addFormRow(statsPanel, sc, 0, "Generation:", generationLabel);
		addFormRow(statsPanel, sc, 1, "Next Phase:", phaseLabel);
		addFormRow(statsPanel, sc, 2, "Active σ:", sigmaLabel);
		addFormRow(statsPanel, sc, 3, "Success Rate:", successRateLabel);
		addFormRow(statsPanel, sc, 4, "Best z:", bestFitnessLabel);
		addFormRow(statsPanel, sc, 5, "Best (x, y):", bestCoordsLabel);
		addFormRow(statsPanel, sc, 6, "Mean z:", meanFitnessLabel);
		statsPanel.setMaximumSize(new Dimension(Integer.MAX_VALUE, 195));

		// --- Convergence Chart ---
		JPanel chartWrapper = new JPanel(new BorderLayout());
		chartWrapper.setBorder(BorderFactory.createTitledBorder("Fitness Convergence"));

		JPanel chartHeader = new JPanel(new FlowLayout(FlowLayout.RIGHT, 4, 0));
		logScaleCheck = new JCheckBox("Log Y Scale", false);
		logScaleCheck.setToolTipText("Toggle logarithmic Y-axis to inspect fine convergence across orders of magnitude");
		logScaleCheck.addActionListener(e -> fitnessChartPanel.setLogScale(logScaleCheck.isSelected()));
		chartHeader.add(logScaleCheck);

		fitnessChartPanel = new FitnessChartPanel();
		chartWrapper.add(chartHeader, BorderLayout.NORTH);
		chartWrapper.add(fitnessChartPanel, BorderLayout.CENTER);

		rightContent.add(paramsPanel);
		rightContent.add(Box.createVerticalStrut(4));
		rightContent.add(statsPanel);
		rightContent.add(Box.createVerticalStrut(4));
		rightContent.add(chartWrapper);

		JScrollPane rightScroll = new JScrollPane(rightContent);
		rightScroll.setBorder(null);
		rightScroll.setHorizontalScrollBarPolicy(JScrollPane.HORIZONTAL_SCROLLBAR_NEVER);
		rightScroll.setPreferredSize(new Dimension(315, 600));
		mainFrame.add(rightScroll, BorderLayout.EAST);
	}

	private static void addFormRow(JPanel panel, GridBagConstraints c, int row, String labelText, Component field) {
		c.gridy = row;
		c.gridwidth = 1;
		c.gridx = 0;
		c.weightx = 0.0;
		panel.add(new JLabel(labelText), c);
		c.gridx = 1;
		c.weightx = 1.0;
		panel.add(field, c);
	}

	private static void initializeBottomPanel() {
		JPanel bottomPanel = new JPanel(new BorderLayout(0, 4));
		bottomPanel.setBorder(new EmptyBorder(2, 6, 4, 6));

		ButtonGroup funcGroup = new ButtonGroup();
		ActionListener rbListener = e -> {
			String funcName = ((JRadioButton) e.getSource()).getText();
			TestFunctionType selected = TestFunctionType.valueOf(funcName);
			TestFunctionControl.setType(selected);

			int recBound = selected.getRecommendedBound();
			suppressSliderEvents = true;
			boundsSlider.setValue(recBound);
			suppressSliderEvents = false;
			boundsValueLabel.setText(String.format("XY Bounds: ±%d", recBound));

			surfaceModel.setXMin(-recBound);
			surfaceModel.setYMin(-recBound);
			surfaceModel.setXMax(recBound);
			surfaceModel.setYMax(recBound);
			plotPanel.setTitleText(funcName);
			updateFormulaLabel();

			replotSurface();
			Control.onFunctionChanged();
		};

		JPanel funcHeaderPanel = new JPanel(new BorderLayout());
		JPanel buttonPanel = new JPanel(new FlowLayout(FlowLayout.CENTER, 6, 2));
		buttonPanel.add(new JLabel("<html><b>Functions:</b></html>"));
		for (TestFunctionType t : TestFunctionType.values()) {
			JRadioButton rb = new JRadioButton(t.toString());
			rb.addActionListener(rbListener);
			funcGroup.add(rb);
			buttonPanel.add(rb);
			if (TestFunctionControl.getType() == t) {
				rb.setSelected(true);
			}
		}

		formulaLabel = new JLabel("", SwingConstants.CENTER);
		formulaLabel.setForeground(new Color(65, 75, 90));
		updateFormulaLabel();

		funcHeaderPanel.add(buttonPanel, BorderLayout.NORTH);
		funcHeaderPanel.add(formulaLabel, BorderLayout.SOUTH);

		detailSlider = new JSlider(MIN_DETAIL, MAX_DETAIL, surfaceModel.getCalcDivisions());
		detailSlider.setMajorTickSpacing(30);
		detailSlider.setMinorTickSpacing(10);
		Hashtable<Integer, JLabel> detailLabels = new Hashtable<>();
		detailLabels.put(Integer.valueOf(MIN_DETAIL), new JLabel(Integer.toString(MIN_DETAIL)));
		detailLabels.put(Integer.valueOf(MAX_DETAIL), new JLabel(Integer.toString(MAX_DETAIL)));
		detailSlider.setLabelTable(detailLabels);
		detailSlider.setPaintTicks(true);
		detailSlider.setPaintLabels(true);

		detailValueLabel = new JLabel("Detail Level: " + detailSlider.getValue(), SwingConstants.CENTER);
		detailSlider.addChangeListener(e -> {
			int val = detailSlider.getValue();
			detailValueLabel.setText("Detail Level: " + val);
			if (!suppressSliderEvents && !detailSlider.getValueIsAdjusting()) {
				surfaceModel.setCalcDivisions(val);
				replotSurface();
			}
		});

		int initBound = TestFunctionControl.getType().getRecommendedBound();
		boundsSlider = new JSlider(MIN_BOUND, MAX_BOUND, initBound);
		Hashtable<Integer, JLabel> boundLabels = new Hashtable<>();
		boundLabels.put(Integer.valueOf(MIN_BOUND), new JLabel("±" + MIN_BOUND));
		boundLabels.put(Integer.valueOf(MAX_BOUND), new JLabel("±" + MAX_BOUND));
		boundsSlider.setLabelTable(boundLabels);
		boundsSlider.setPaintLabels(true);

		boundsValueLabel = new JLabel("XY Bounds: ±" + initBound, SwingConstants.CENTER);
		boundsSlider.addChangeListener(e -> {
			int val = boundsSlider.getValue();
			boundsValueLabel.setText("XY Bounds: ±" + val);
			if (!suppressSliderEvents && !boundsSlider.getValueIsAdjusting()) {
				surfaceModel.setXMin(-val);
				surfaceModel.setYMin(-val);
				surfaceModel.setXMax(val);
				surfaceModel.setYMax(val);
				replotSurface();
				Control.onBoundsChanged();
			}
		});

		JPanel sliderPanel = new JPanel(new GridLayout(1, 2, 12, 0));
		sliderPanel.setBorder(BorderFactory.createEtchedBorder());

		JPanel sliderLeft = new JPanel(new BorderLayout());
		sliderLeft.setBorder(new EmptyBorder(4, 8, 2, 8));
		sliderLeft.add(detailValueLabel, BorderLayout.NORTH);
		sliderLeft.add(detailSlider, BorderLayout.CENTER);

		JPanel sliderRight = new JPanel(new BorderLayout());
		sliderRight.setBorder(new EmptyBorder(4, 8, 2, 8));
		sliderRight.add(boundsValueLabel, BorderLayout.NORTH);
		sliderRight.add(boundsSlider, BorderLayout.CENTER);

		sliderPanel.add(sliderLeft);
		sliderPanel.add(sliderRight);

		bottomPanel.add(funcHeaderPanel, BorderLayout.NORTH);
		bottomPanel.add(sliderPanel, BorderLayout.CENTER);

		mainFrame.add(bottomPanel, BorderLayout.SOUTH);
	}

	private static void updateFormulaLabel() {
		TestFunctionType t = TestFunctionControl.getType();
		formulaLabel.setText(t.getFormula() + "   |   " + t.getOptimumInfo());
	}

	private static void replotSurface() {
		TestFunctionControl.resetBounds();
		surfaceModel.plot().run();
		float minZ = TestFunctionControl.getMinValue();
		float maxZ = TestFunctionControl.getMaxValue();
		if (minZ < maxZ) {
			surfaceModel.setZMin(minZ);
			surfaceModel.setZMax(maxZ);
		}
		plotPanel.repaint();
	}

	private static void stopAutoRun() {
		if (autoRunTimer != null && autoRunTimer.isRunning()) {
			autoRunTimer.stop();
		}
		if (playButton != null && playButton.isSelected()) {
			playButton.setSelected(false);
			playButton.setText("Play");
		}
	}

	private static final ActionListener buttonsListener = new ActionListener() {
		@Override
		public void actionPerformed(ActionEvent e) {
			Object src = e.getSource();
			if (src == stepButton) {
				stopAutoRun();
				Control.step();
				resetButton.setText("Reset");
			} else if (src == stepGenButton) {
				stopAutoRun();
				Control.stepGeneration();
				resetButton.setText("Reset");
			} else if (src == playButton) {
				if (playButton.isSelected()) {
					playButton.setText("Pause");
					if (!ESControl.isInitialized()) {
						Control.popInitialize();
						resetButton.setText("Reset");
					}
					autoRunTimer.start();
				} else {
					stopAutoRun();
				}
			} else if (src == clearButton) {
				stopAutoRun();
				Control.clear();
				resetButton.setText("Initialize");
			} else if (src == resetButton) {
				stopAutoRun();
				if ("Initialize".equals(resetButton.getText())) {
					Control.popInitialize();
					resetButton.setText("Reset");
				} else {
					Control.reset();
				}
			} else if (src == resetCamButton) {
				plotPanel.getSurface().resetView();
			} else if (src == showPreviousCheck) {
				boolean show = showPreviousCheck.isSelected();
				if (show) {
					for (Organism o : ESControl.getPrevOrganisms()) {
						o.setDefaultTypeColor();
						plotPanel.getSurface().addPoint(o);
					}
				} else {
					for (Organism o : ESControl.getPrevOrganisms()) {
						removeOrganismFromPlot(o);
					}
				}
				plotPanel.repaint();
			} else if (src == showTrajectoryCheck) {
				plotPanel.getSurface().setShowTrajectory(showTrajectoryCheck.isSelected());
				plotPanel.repaint();
			} else if (src == showOptimumCheck) {
				plotPanel.getSurface().setShowOptimumMarkers(showOptimumCheck.isSelected());
				plotPanel.repaint();
			} else if (src == showLineageCheck) {
				plotPanel.getSurface().setShowLineage(showLineageCheck.isSelected());
				plotPanel.repaint();
			} else if (src == showCoordsCheck) {
				JSurface.setPrintingPointCoords(showCoordsCheck.isSelected());
				plotPanel.repaint();
			} else if (src == plotOptionsToggle) {
				plotPanel.setConfigurationVisible(plotOptionsToggle.isSelected());
			} else if (src == exportPngButton) {
				exportPlot("PNG Image (*.png)", "png");
			} else if (src == exportSvgButton) {
				exportPlot("SVG Vector Graphic (*.svg)", "svg");
			} else if (src == exportCsvButton) {
				exportCsv();
			}
		}
	};

	private static void exportPlot(String description, String ext) {
		stopAutoRun();
		JFileChooser chooser = new JFileChooser();
		chooser.setDialogTitle("Export Surface Plot as " + ext.toUpperCase());
		chooser.setFileFilter(new FileNameExtensionFilter(description, ext));
		chooser.setSelectedFile(new File(TestFunctionControl.getType().name().toLowerCase() + "-gen" + ESControl.getGeneration() + "." + ext));
		if (chooser.showSaveDialog(mainFrame) != JFileChooser.APPROVE_OPTION) {
			return;
		}
		File file = chooser.getSelectedFile();
		if (!file.getName().toLowerCase().endsWith("." + ext)) {
			file = new File(file.getParentFile(), file.getName() + "." + ext);
		}
		try {
			if ("png".equals(ext)) {
				plotPanel.getSurface().doExportPNG(file);
			} else {
				plotPanel.getSurface().doExportSVG(file);
			}
			JOptionPane.showMessageDialog(mainFrame, "Exported plot to:\n" + file.getAbsolutePath(),
					"Export Complete", JOptionPane.INFORMATION_MESSAGE);
		} catch (Exception ex) {
			JOptionPane.showMessageDialog(mainFrame, "Failed to export plot:\n" + ex.getMessage(),
					"Export Error", JOptionPane.ERROR_MESSAGE);
		}
	}

	private static void exportCsv() {
		stopAutoRun();
		if (ESControl.getHistoryRecords().isEmpty()) {
			JOptionPane.showMessageDialog(mainFrame,
					"No run history yet. Initialize or step through at least one generation first.",
					"Export CSV", JOptionPane.INFORMATION_MESSAGE);
			return;
		}
		JFileChooser chooser = new JFileChooser();
		chooser.setDialogTitle("Export Run Telemetry as CSV");
		chooser.setFileFilter(new FileNameExtensionFilter("CSV File (*.csv)", "csv"));
		chooser.setSelectedFile(new File(TestFunctionControl.getType().name().toLowerCase() + "-es-history.csv"));
		if (chooser.showSaveDialog(mainFrame) != JFileChooser.APPROVE_OPTION) {
			return;
		}
		File file = chooser.getSelectedFile();
		if (!file.getName().toLowerCase().endsWith(".csv")) {
			file = new File(file.getParentFile(), file.getName() + ".csv");
		}
		try {
			ESControl.exportHistoryCsv(file);
			JOptionPane.showMessageDialog(mainFrame, "Exported telemetry CSV to:\n" + file.getAbsolutePath(),
					"Export Complete", JOptionPane.INFORMATION_MESSAGE);
		} catch (Exception ex) {
			JOptionPane.showMessageDialog(mainFrame, "Failed to export CSV:\n" + ex.getMessage(),
					"Export Error", JOptionPane.ERROR_MESSAGE);
		}
	}

	/**
	 * Updates the telemetry labels, population count, and convergence chart from {@link ESControl}.
	 */
	public static void refreshTelemetry() {
		if (generationLabel == null) {
			return;
		}
		generationLabel.setText(Integer.toString(ESControl.getGeneration()));
		phaseLabel.setText(ESControl.getNextState().name());
		sigmaLabel.setText(String.format("%.4f", ESControl.getEffectiveMutationStrength()));
		successRateLabel.setText(ESControl.getGeneration() > 1
				? String.format("%.1f%%", ESControl.getLastSuccessRate() * 100.0)
				: "—");

		Organism best = ESControl.getBestOrganism();
		if (best != null) {
			bestFitnessLabel.setText(String.format("%.5f", best.getZ()));
			bestCoordsLabel.setText(String.format("(%.3f, %.3f)", best.getX(), best.getY()));
		} else {
			bestFitnessLabel.setText("—");
			bestCoordsLabel.setText("—");
		}

		double mean = ESControl.getMeanFitness();
		meanFitnessLabel.setText(Double.isFinite(mean) ? String.format("%.4f", mean) : "—");

		if (populationCountLabel != null) {
			int cur = ESControl.getCurrentOrganisms().size();
			int par = ESControl.getParents().size();
			populationCountLabel.setText(String.format("%d active  (%d parents)", cur + par, par));
		}

		if (fitnessChartPanel != null) {
			fitnessChartPanel.setHistory(ESControl.getBestHistory(), ESControl.getMeanHistory());
		}
	}

	public static void setTrajectory(List<Point3D> trajectory) {
		if (plotPanel != null) {
			plotPanel.getSurface().setTrajectory(trajectory);
			plotPanel.repaint();
		}
	}

	public static void setOptimumMarkers(List<Point3D> markers) {
		if (plotPanel != null) {
			plotPanel.getSurface().setOptimumMarkers(markers);
			plotPanel.repaint();
		}
	}

	public static void setLineageSegments(List<Point3D[]> segments) {
		if (plotPanel != null) {
			plotPanel.getSurface().setLineageSegments(segments);
			plotPanel.repaint();
		}
	}

	public static float[] getBounds() {
		return new float[] {
				surfaceModel.getXMin(),
				surfaceModel.getYMin(),
				surfaceModel.getXMax(),
				surfaceModel.getYMax()
		};
	}

	private static void selectOrganisms(List<Organism> lst) {
		for (Organism o : lst) {
			setOrganismColor(o, Color.MAGENTA);
		}
	}

	private static void resetOrganismColors() {
		for (Organism o : shownOrganisms) {
			o.setDefaultTypeColor();
		}
	}

	public static void clearShownPoints() {
		if (populationList != null) {
			populationList.clearSelection();
		}
		if (popListModel != null) {
			popListModel.clear();
		}
		if (shownOrganisms != null) {
			shownOrganisms.clear();
		}
		if (plotPanel != null) {
			plotPanel.getSurface().clearPoints();
			plotPanel.repaint();
		}
	}

	private static void listPoint(Organism o) {
		popListModel.addElement(o);
	}

	public static void showPoints(List<Organism> lst) {
		if (lst == null || lst.isEmpty()) {
			return;
		}
		for (Organism o : lst) {
			o.setDefaultTypeColor();
			if (o.getPointType() == PointType.PREVIOUS) {
				if (showPreviousCheck.isSelected()) {
					plotPanel.getSurface().addPoint(o);
				}
			} else {
				plotPanel.getSurface().addPoint(o);
			}

			shownOrganisms.add(o);
			if (o.getPointType() == PointType.CURRENT || o.getPointType() == PointType.PARENT) {
				listPoint(o);
			}
		}
		plotPanel.repaint();
	}

	private static void setOrganismColor(Organism o, Color c) {
		plotPanel.getSurface().setPointColor(o.getX(), o.getY(), c);
	}

	private static void removeOrganismFromPlot(Organism o) {
		plotPanel.getSurface().removePoint(o);
	}

	private static JLabel makeLegendLabel(Color color, String text) {
		JLabel lbl = new JLabel(text, new ColorDotIcon(color, 9), SwingConstants.LEFT);
		lbl.setFont(lbl.getFont().deriveFont(Font.PLAIN, 10.5f));
		return lbl;
	}

	private static class ColorDotIcon implements Icon {
		private final Color color;
		private final int size;

		ColorDotIcon(Color color, int size) {
			this.color = color;
			this.size = size;
		}

		@Override
		public void paintIcon(Component c, Graphics g, int x, int y) {
			Graphics2D g2 = (Graphics2D) g.create();
			try {
				g2.setRenderingHint(RenderingHints.KEY_ANTIALIASING, RenderingHints.VALUE_ANTIALIAS_ON);
				g2.setColor(color);
				g2.fillOval(x, y, size, size);
				g2.setColor(Color.DARK_GRAY);
				g2.drawOval(x, y, size, size);
			} finally {
				g2.dispose();
			}
		}

		@Override
		public int getIconWidth() {
			return size;
		}

		@Override
		public int getIconHeight() {
			return size;
		}
	}

	@SuppressWarnings("serial")
	private static class OrganismListCellRenderer extends DefaultListCellRenderer {
		@Override
		public Component getListCellRendererComponent(JList<?> list, Object value, int index,
				boolean isSelected, boolean cellHasFocus) {
			super.getListCellRendererComponent(list, value, index, isSelected, cellHasFocus);
			if (value instanceof Organism) {
				Organism o = (Organism) value;
				setIcon(new ColorDotIcon(isSelected ? Color.MAGENTA : o.getOrganismColor(), 8));
				setText(String.format("#%-3d %s", index + 1, o.toString()));
			}
			return this;
		}
	}

	private static class PopulationPanelSelectionListener implements ListSelectionListener {
		@Override
		public void valueChanged(ListSelectionEvent e) {
			if (e.getValueIsAdjusting()) {
				return;
			}
			resetOrganismColors();
			selectOrganisms(populationList.getSelectedValuesList());
			plotPanel.repaint();
		}
	}
}
