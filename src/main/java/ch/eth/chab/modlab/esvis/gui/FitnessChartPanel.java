package ch.eth.chab.modlab.esvis.gui;

import java.awt.BasicStroke;
import java.awt.Color;
import java.awt.Dimension;
import java.awt.Font;
import java.awt.FontMetrics;
import java.awt.Graphics;
import java.awt.Graphics2D;
import java.awt.RenderingHints;
import java.util.Collections;
import java.util.List;

import javax.swing.JPanel;

/**
 * Lightweight Swing panel that plots Best and Mean fitness convergence across generations
 * with support for both linear and logarithmic Y-axis scaling.
 */
@SuppressWarnings("serial")
public class FitnessChartPanel extends JPanel {

	private static final Color BG_COLOR = Color.WHITE;
	private static final Color GRID_COLOR = new Color(230, 234, 240);
	private static final Color AXIS_COLOR = new Color(130, 140, 155);
	private static final Color BEST_LINE_COLOR = new Color(0, 165, 65);
	private static final Color MEAN_LINE_COLOR = new Color(50, 115, 220);

	private static final double LOG_EPSILON = 1e-7;

	private List<Double> bestHistory = Collections.emptyList();
	private List<Double> meanHistory = Collections.emptyList();
	private boolean logScale = false;

	public FitnessChartPanel() {
		setPreferredSize(new Dimension(265, 175));
		setMinimumSize(new Dimension(220, 145));
		setBackground(BG_COLOR);
	}

	/**
	 * Updates the plotted fitness series and schedules a repaint.
	 */
	public void setHistory(List<Double> bestHistory, List<Double> meanHistory) {
		this.bestHistory = bestHistory != null ? bestHistory : Collections.emptyList();
		this.meanHistory = meanHistory != null ? meanHistory : Collections.emptyList();
		repaint();
	}

	/**
	 * Enables or disables logarithmic Y-axis scaling.
	 */
	public void setLogScale(boolean logScale) {
		this.logScale = logScale;
		repaint();
	}

	public boolean isLogScale() {
		return logScale;
	}

	@Override
	protected void paintComponent(Graphics g) {
		super.paintComponent(g);
		Graphics2D g2 = (Graphics2D) g.create();
		try {
			g2.setRenderingHint(RenderingHints.KEY_ANTIALIASING, RenderingHints.VALUE_ANTIALIAS_ON);
			g2.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING, RenderingHints.VALUE_TEXT_ANTIALIAS_ON);

			int w = getWidth();
			int h = getHeight();
			g2.setColor(BG_COLOR);
			g2.fillRect(0, 0, w, h);

			int padLeft = 48;
			int padRight = 12;
			int padTop = 22;
			int padBottom = 22;
			int plotW = Math.max(10, w - padLeft - padRight);
			int plotH = Math.max(10, h - padTop - padBottom);

			// Legend at top
			g2.setFont(getFont().deriveFont(Font.PLAIN, 10.5f));
			drawLegendItem(g2, padLeft, 13, BEST_LINE_COLOR, "Best z");
			drawLegendItem(g2, padLeft + 60, 13, MEAN_LINE_COLOR, "Mean z");
			if (logScale) {
				g2.setColor(AXIS_COLOR);
				g2.drawString("(log10)", padLeft + 128, 13);
			}

			// Plot frame & gridlines
			g2.setColor(GRID_COLOR);
			for (int i = 0; i <= 4; i++) {
				int gy = padTop + (plotH * i) / 4;
				g2.drawLine(padLeft, gy, padLeft + plotW, gy);
			}
			g2.setColor(AXIS_COLOR);
			g2.drawRect(padLeft, padTop, plotW, plotH);

			if (bestHistory.isEmpty()) {
				g2.setColor(AXIS_COLOR);
				String msg = "Initialize or Play to view convergence";
				FontMetrics fm = g2.getFontMetrics();
				g2.drawString(msg, padLeft + (plotW - fm.stringWidth(msg)) / 2, padTop + plotH / 2 + fm.getAscent() / 2);
				return;
			}

			double rawMin = Double.POSITIVE_INFINITY;
			double rawMax = Double.NEGATIVE_INFINITY;
			for (double v : bestHistory) {
				if (Double.isFinite(v)) {
					rawMin = Math.min(rawMin, v);
					rawMax = Math.max(rawMax, v);
				}
			}
			for (double v : meanHistory) {
				if (Double.isFinite(v)) {
					rawMin = Math.min(rawMin, v);
					rawMax = Math.max(rawMax, v);
				}
			}
			if (!Double.isFinite(rawMin) || !Double.isFinite(rawMax)) {
				return;
			}

			// Shift into positive domain when log-scaling functions with negative/zero values
			double shift = (logScale && rawMin <= 0.0) ? (-rawMin + LOG_EPSILON) : 0.0;
			double tMin = transform(rawMin, shift);
			double tMax = transform(rawMax, shift);
			if (Math.abs(tMax - tMin) < 1e-9) {
				tMax = tMin + 1.0;
			}

			// Y-axis tick labels (displayed in original fitness units)
			g2.setColor(AXIS_COLOR);
			g2.setFont(getFont().deriveFont(Font.PLAIN, 10f));
			FontMetrics fm = g2.getFontMetrics();
			for (int i = 0; i <= 2; i++) {
				double frac = 1.0 - (i / 2.0);
				double tVal = tMin + frac * (tMax - tMin);
				double origVal = inverseTransform(tVal, shift);
				String label = formatCompact(origVal);
				int y = padTop + (plotH * i) / 2 + fm.getAscent() / 2 - 1;
				g2.drawString(label, Math.max(2, padLeft - fm.stringWidth(label) - 4), y);
			}

			// X-axis generation labels
			int count = bestHistory.size();
			String xStart = "1";
			String xEnd = "Gen " + count;
			g2.drawString(xStart, padLeft, h - 6);
			g2.drawString(xEnd, padLeft + plotW - fm.stringWidth(xEnd), h - 6);

			// Series lines
			drawSeries(g2, meanHistory, padLeft, padTop, plotW, plotH, tMin, tMax, shift, MEAN_LINE_COLOR, 1.5f);
			drawSeries(g2, bestHistory, padLeft, padTop, plotW, plotH, tMin, tMax, shift, BEST_LINE_COLOR, 2.2f);
		} finally {
			g2.dispose();
		}
	}

	private double transform(double raw, double shift) {
		if (!logScale) {
			return raw;
		}
		return Math.log10(Math.max(LOG_EPSILON, raw + shift));
	}

	private double inverseTransform(double transformed, double shift) {
		if (!logScale) {
			return transformed;
		}
		return Math.pow(10.0, transformed) - shift;
	}

	private void drawLegendItem(Graphics2D g2, int x, int y, Color color, String label) {
		g2.setColor(color);
		g2.fillRect(x, y - 6, 10, 4);
		g2.setColor(Color.DARK_GRAY);
		g2.drawString(label, x + 14, y);
	}

	private void drawSeries(Graphics2D g2, List<Double> values, int padLeft, int padTop, int plotW, int plotH,
			double tMin, double tMax, double shift, Color color, float strokeWidth) {
		int n = values.size();
		if (n == 0) {
			return;
		}
		g2.setColor(color);
		g2.setStroke(new BasicStroke(strokeWidth, BasicStroke.CAP_ROUND, BasicStroke.JOIN_ROUND));
		if (n == 1) {
			int py = toY(transform(values.get(0), shift), padTop, plotH, tMin, tMax);
			g2.fillOval(padLeft + plotW / 2 - 3, py - 3, 6, 6);
			return;
		}
		int prevX = padLeft;
		int prevY = toY(transform(values.get(0), shift), padTop, plotH, tMin, tMax);
		for (int i = 1; i < n; i++) {
			int curX = padLeft + (int) Math.round((double) i / (n - 1) * plotW);
			int curY = toY(transform(values.get(i), shift), padTop, plotH, tMin, tMax);
			g2.drawLine(prevX, prevY, curX, curY);
			prevX = curX;
			prevY = curY;
		}
	}

	private int toY(double tVal, int padTop, int plotH, double tMin, double tMax) {
		double norm = (tVal - tMin) / (tMax - tMin);
		norm = Math.max(0.0, Math.min(1.0, norm));
		return padTop + plotH - (int) Math.round(norm * plotH);
	}

	private static String formatCompact(double value) {
		double abs = Math.abs(value);
		if (abs < 1e-12) {
			return "0";
		}
		if (abs >= 10000.0 || abs < 0.01) {
			return String.format("%.1e", value);
		}
		if (abs >= 100.0) {
			return String.format("%.0f", value);
		}
		return String.format("%.2f", value);
	}
}
