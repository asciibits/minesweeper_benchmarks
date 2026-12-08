import java.io.BufferedReader;
import java.io.FileReader;
import java.io.IOException;
import java.math.BigDecimal;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;

import minesweeper.gamestate.GameStateModel;
import minesweeper.gamestate.MoveMethod;
import minesweeper.settings.GameSettings;
import minesweeper.solver.Solver;
import minesweeper.solver.settings.SolverSettings;
import minesweeper.solver.utility.BinomialCache;
import minesweeper.structure.Action;
import minesweeper.structure.Location;

public class Main {

    private static class CorpusEntry {
        final GameSettings settings;
        final Location start;
        final int[][] board;

        CorpusEntry(GameSettings settings, Location start, int[][] board) {
            this.settings = settings;
            this.start = start;
            this.board = board;
        }
    }

    private static List<CorpusEntry> loadCorpus(Path path) throws IOException {
        List<CorpusEntry> entries = new ArrayList<>();
        try (BufferedReader reader = new BufferedReader(new FileReader(path.toFile()))) {
            String line;
            while ((line = reader.readLine()) != null) {
                line = line.trim();
                if (line.isEmpty()) {
                    continue;
                }
                String[] parts = line.split("\\s+");
                int w = Integer.parseInt(parts[0]);
                int h = Integer.parseInt(parts[1]);
                int m = Integer.parseInt(parts[2]);
                int sx = Integer.parseInt(parts[3]);
                int sy = Integer.parseInt(parts[4]);

                List<Location> mines = new ArrayList<>(parts.length - 5);
                for (int i = 5; i < parts.length; i++) {
                    String[] xy = parts[i].split(",");
                    mines.add(new Location(Integer.parseInt(xy[0]), Integer.parseInt(xy[1])));
                }

                entries.add(new CorpusEntry(
                    GameSettings.create(w, h, m),
                    new Location(sx, sy),
                    CorpusGameState.buildBoard(w, h, mines)
                ));
            }
        }
        return entries;
    }

    private static boolean solveBoard(CorpusEntry entry, SolverSettings solverSettings, BinomialCache bc) {
        CorpusGameState gs = new CorpusGameState(entry.settings, entry.board);
        gs.doAction(new Action(entry.start, Action.CLEAR, MoveMethod.BOOK, "", BigDecimal.ONE));

        Solver solver = new Solver(gs, solverSettings, false);
        solver.setBinomialCache(bc);

        while (gs.getGameState() != GameStateModel.WON && gs.getGameState() != GameStateModel.LOST) {
            solver.start();
            Action[] moves = solver.getResult();
            if (moves == null || moves.length == 0) {
                break;
            }
            for (Action move : moves) {
                gs.doAction(move);
                int state = gs.getGameState();
                if (state == GameStateModel.WON || state == GameStateModel.LOST) {
                    break;
                }
            }
        }
        return gs.getGameState() == GameStateModel.WON;
    }

    public static void main(String[] args) throws Exception {
        Path corpusPath = args.length > 0
            ? Paths.get(args[0])
            : Paths.get("../../corpus/expert_easy.txt");

        List<CorpusEntry> entries = loadCorpus(corpusPath);
        if (entries.isEmpty()) {
            throw new IllegalStateException("Corpus is empty: " + corpusPath);
        }

        SolverSettings solverSettings = new SolverSettings()
            .setSingleThread(true)
            .lockSettings();
        BinomialCache bc = new BinomialCache(5000, Solver.BINOMIAL_CACHE_LIMIT, Solver.binomialEngine);

        // Warmup (500 boards is plenty for JVM C2 JIT to compile hot paths)
        int warmup = Math.min(entries.size(), 500);
        for (int i = 0; i < warmup; i++) {
            solveBoard(entries.get(i), solverSettings, bc);
        }

        // Timed batch
        int wins = 0;
        long wonNs = 0;
        long t0 = System.nanoTime();
        for (CorpusEntry entry : entries) {
            long bt0 = System.nanoTime();
            if (solveBoard(entry, solverSettings, bc)) {
                wonNs += System.nanoTime() - bt0;
                wins++;
            }
        }
        long elapsedNs = System.nanoTime() - t0;

        double elapsedSec = elapsedNs / 1e9;
        double usPerBoard = (elapsedNs / 1e3) / entries.size();
        double usPerWon = wins > 0 ? (wonNs / 1e3) / wins : 0.0;
        System.out.printf(
            "[java] %d boards (%d won) in %.2fs (%.2f us/board, %.2f us/won)%n",
            entries.size(),
            wins,
            elapsedSec,
            usPerBoard,
            usPerWon
        );
    }
}
