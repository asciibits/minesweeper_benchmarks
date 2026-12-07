import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.Collection;
import java.util.List;

import minesweeper.gamestate.GameStateModel;
import minesweeper.gamestate.GameStateModelViewer;
import minesweeper.gamestate.MoveMethod;
import minesweeper.settings.GameSettings;
import minesweeper.structure.Action;
import minesweeper.structure.Location;

public class CorpusGameState extends GameStateModelViewer {

    private final int[][] board;

    public CorpusGameState(GameSettings gameSettings, int[][] board) {
        super(gameSettings, 0L);
        this.board = board;
    }

    public static int[][] buildBoard(int width, int height, List<Location> mines) {
        int[][] board = new int[width][height];
        for (Location m : mines) {
            board[m.x][m.y] = GameStateModel.MINE;
            for (int j = 0; j < DX.length; j++) {
                int nx = m.x + DX[j];
                int ny = m.y + DY[j];
                if (nx >= 0 && nx < width && ny >= 0 && ny < height) {
                    if (board[nx][ny] != GameStateModel.MINE) {
                        board[nx][ny]++;
                    }
                }
            }
        }
        return board;
    }

    @Override
    protected void startHandle(Location m) {
        // Board is already populated from corpus
    }

    @Override
    protected void placeFlagHandle(Location m) {
        // Nothing to do
    }

    @Override
    protected int queryHandle(int x, int y) {
        return board[x][y];
    }

    @Override
    public List<Action> identifyLocations(Collection<? extends Location> locs) {
        List<Action> actions = new ArrayList<>(locs.size());
        for (Location loc : locs) {
            int value = this.board[loc.x][loc.y];
            if (value == GameStateModel.MINE) {
                actions.add(new Action(loc, Action.FLAG, MoveMethod.CHEAT, "", BigDecimal.ONE));
            } else {
                actions.add(new Action(loc, Action.CLEAR, MoveMethod.CHEAT, "", BigDecimal.ONE));
            }
        }
        return actions;
    }

    @Override
    protected boolean clearSquareHitMine(Location m) {
        if (board[m.x][m.y] == 0) {
            explode(m);
        }
        return board[m.x][m.y] == GameStateModel.MINE;
    }

    @Override
    public int privilegedQuery(Location m, boolean showMines) {
        int result = query(m);
        if (result == GameStateModel.MINE) {
            return GameStateModel.EXPLODED_MINE;
        }
        if (showMines && result == GameStateModel.HIDDEN && board[m.x][m.y] == GameStateModel.MINE) {
            return GameStateModel.MINE;
        }
        if (showMines && result == GameStateModel.FLAG && board[m.x][m.y] != GameStateModel.MINE) {
            return GameStateModel.BAD_FLAG;
        }
        return result;
    }

    @Override
    protected boolean clearSurroundHandle(Location m) {
        for (int j = 0; j < DX.length; j++) {
            int nx = m.x + DX[j];
            int ny = m.y + DY[j];
            if (nx >= 0 && nx < this.width && ny >= 0 && ny < this.height) {
                clearSquare(new Location(nx, ny));
            }
        }
        return true;
    }

    @Override
    public String showGameKey() {
        return "Corpus";
    }
}
