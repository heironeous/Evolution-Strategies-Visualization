package ch.eth.chab.modlab.esvis.main;

import javax.swing.SwingUtilities;
import javax.swing.UIManager;

import ch.eth.chab.modlab.esvis.control.Control;

/**
 * Application entry point for the Evolution Strategies Visualization desktop application.
 */
public class Main {

	/**
	 * Applies the native system Look &amp; Feel and launches the Swing GUI on the Event Dispatch Thread.
	 *
	 * @param args command-line arguments (unused)
	 */
	public static void main(String[] args) {
		SwingUtilities.invokeLater(() -> {
			try {
				UIManager.setLookAndFeel(UIManager.getSystemLookAndFeelClassName());
			} catch (Exception ignored) {
				// Fall back to default Swing Look & Feel if system L&F is unavailable
			}
			Control.initialize();
		});
	}
}
