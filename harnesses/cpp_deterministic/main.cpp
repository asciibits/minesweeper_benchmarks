#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <fstream>
#include <sstream>
#include <string>
#include <vector>

struct Board {
    int w, h, mines, sx, sy;
    std::vector<uint8_t> is_mine;
    std::vector<uint8_t> adj;
};

static std::vector<Board> load_corpus(const char* path) {
    std::ifstream in(path);
    std::vector<Board> boards;
    std::string line;
    while (std::getline(in, line)) {
        if (line.empty()) continue;
        std::istringstream iss(line);
        Board b;
        if (!(iss >> b.w >> b.h >> b.mines >> b.sx >> b.sy)) continue;
        b.is_mine.assign(b.w * b.h, 0);
        b.adj.assign(b.w * b.h, 0);
        std::string tok;
        while (iss >> tok) {
            auto comma = tok.find(',');
            int mx = std::stoi(tok.substr(0, comma));
            int my = std::stoi(tok.substr(comma + 1));
            b.is_mine[my * b.w + mx] = 1;
        }
        for (int y = 0; y < b.h; ++y) {
            for (int x = 0; x < b.w; ++x) {
                if (b.is_mine[y * b.w + x]) continue;
                uint8_t c = 0;
                for (int dy = -1; dy <= 1; ++dy) {
                    for (int dx = -1; dx <= 1; ++dx) {
                        if (dx == 0 && dy == 0) continue;
                        int nx = x + dx, ny = y + dy;
                        if (nx >= 0 && nx < b.w && ny >= 0 && ny < b.h) {
                            c += b.is_mine[ny * b.w + nx];
                        }
                    }
                }
                b.adj[y * b.w + x] = c;
            }
        }
        boards.push_back(std::move(b));
    }
    return boards;
}

static bool solve_board(const Board& b) {
    const int n = b.w * b.h;
    const int target_safe = n - b.mines;
    // state: 0 = covered, 1 = revealed, 2 = flagged
    uint8_t state[4096];
    std::fill_n(state, n, 0);

    int queue[4096];
    int qh = 0, qt = 0;
    int revealed_count = 0;

    auto reveal = [&](int idx) {
        if (state[idx] != 0) return true;
        if (b.is_mine[idx]) return false;
        state[idx] = 1;
        ++revealed_count;
        if (b.adj[idx] == 0) {
            queue[qt++] = idx;
            while (qh < qt) {
                int cur = queue[qh++];
                int cx = cur % b.w;
                int cy = cur / b.w;
                for (int dy = -1; dy <= 1; ++dy) {
                    int ny = cy + dy;
                    if (ny < 0 || ny >= b.h) continue;
                    for (int dx = -1; dx <= 1; ++dx) {
                        int nx = cx + dx;
                        if (nx < 0 || nx >= b.w || (dx == 0 && dy == 0)) continue;
                        int nidx = ny * b.w + nx;
                        if (state[nidx] == 0 && !b.is_mine[nidx]) {
                            state[nidx] = 1;
                            ++revealed_count;
                            if (b.adj[nidx] == 0) {
                                queue[qt++] = nidx;
                            }
                        }
                    }
                }
            }
        }
        return true;
    };

    if (!reveal(b.sy * b.w + b.sx)) return false;

    while (revealed_count < target_safe) {
        bool progressed = false;

        // 1. Single-point pass
        for (int idx = 0; idx < n; ++idx) {
            if (state[idx] != 1 || b.adj[idx] == 0) continue;
            int cx = idx % b.w;
            int cy = idx / b.w;
            int cov[8];
            int cov_cnt = 0;
            int flagged_cnt = 0;
            for (int dy = -1; dy <= 1; ++dy) {
                int ny = cy + dy;
                if (ny < 0 || ny >= b.h) continue;
                for (int dx = -1; dx <= 1; ++dx) {
                    int nx = cx + dx;
                    if (nx < 0 || nx >= b.w || (dx == 0 && dy == 0)) continue;
                    int nidx = ny * b.w + nx;
                    if (state[nidx] == 0) cov[cov_cnt++] = nidx;
                    else if (state[nidx] == 2) ++flagged_cnt;
                }
            }
            if (cov_cnt == 0) continue;
            int rem = b.adj[idx] - flagged_cnt;
            if (rem == 0) {
                for (int i = 0; i < cov_cnt; ++i) {
                    if (!reveal(cov[i])) return false;
                }
                progressed = true;
            } else if (rem == cov_cnt) {
                for (int i = 0; i < cov_cnt; ++i) {
                    state[cov[i]] = 2;
                }
                progressed = true;
            }
        }
        if (progressed) continue;

        // 2. Coupled-pair subset reduction pass
        struct Constraint {
            int rem;
            int cnt;
            int cells[8];
        };
        Constraint cs[4096];
        int cs_cnt = 0;
        for (int idx = 0; idx < n; ++idx) {
            if (state[idx] != 1 || b.adj[idx] == 0) continue;
            int cx = idx % b.w;
            int cy = idx / b.w;
            Constraint c;
            c.cnt = 0;
            int flagged_cnt = 0;
            for (int dy = -1; dy <= 1; ++dy) {
                int ny = cy + dy;
                if (ny < 0 || ny >= b.h) continue;
                for (int dx = -1; dx <= 1; ++dx) {
                    int nx = cx + dx;
                    if (nx < 0 || nx >= b.w || (dx == 0 && dy == 0)) continue;
                    int nidx = ny * b.w + nx;
                    if (state[nidx] == 0) c.cells[c.cnt++] = nidx;
                    else if (state[nidx] == 2) ++flagged_cnt;
                }
            }
            if (c.cnt > 0) {
                c.rem = b.adj[idx] - flagged_cnt;
                cs[cs_cnt++] = c;
            }
        }

        for (int i = 0; i < cs_cnt && !progressed; ++i) {
            for (int j = 0; j < cs_cnt; ++j) {
                if (i == j || cs[i].cnt >= cs[j].cnt) continue;
                // Check if cs[i] is a subset of cs[j]
                bool subset = true;
                for (int a = 0; a < cs[i].cnt; ++a) {
                    bool found = false;
                    for (int k = 0; k < cs[j].cnt; ++k) {
                        if (cs[i].cells[a] == cs[j].cells[k]) {
                            found = true;
                            break;
                        }
                    }
                    if (!found) {
                        subset = false;
                        break;
                    }
                }
                if (!subset) continue;
                int diff_rem = cs[j].rem - cs[i].rem;
                int diff_cnt = cs[j].cnt - cs[i].cnt;
                if (diff_rem == 0) {
                    for (int k = 0; k < cs[j].cnt; ++k) {
                        bool in_i = false;
                        for (int a = 0; a < cs[i].cnt; ++a) {
                            if (cs[j].cells[k] == cs[i].cells[a]) {
                                in_i = true;
                                break;
                            }
                        }
                        if (!in_i && !reveal(cs[j].cells[k])) return false;
                    }
                    progressed = true;
                    break;
                } else if (diff_rem == diff_cnt) {
                    for (int k = 0; k < cs[j].cnt; ++k) {
                        bool in_i = false;
                        for (int a = 0; a < cs[i].cnt; ++a) {
                            if (cs[j].cells[k] == cs[i].cells[a]) {
                                in_i = true;
                                break;
                            }
                        }
                        if (!in_i) state[cs[j].cells[k]] = 2;
                    }
                    progressed = true;
                    break;
                }
            }
        }

        if (!progressed) break;
    }

    return revealed_count == target_safe;
}

int main(int argc, char** argv) {
    const char* path = argc > 1 ? argv[1] : "../../corpus/expert_easy.txt";
    auto boards = load_corpus(path);
    if (boards.empty()) {
        std::fprintf(stderr, "Empty corpus: %s\n", path);
        return 1;
    }

    int warmup = boards.size() < 50 ? static_cast<int>(boards.size()) : 50;
    for (int i = 0; i < warmup; ++i) {
        solve_board(boards[i]);
    }

    int wins = 0;
    double won_ns = 0.0;
    auto t0 = std::chrono::steady_clock::now();
    for (const auto& b : boards) {
        auto bt0 = std::chrono::steady_clock::now();
        if (solve_board(b)) {
            won_ns += std::chrono::duration<double, std::nano>(std::chrono::steady_clock::now() - bt0).count();
            ++wins;
        }
    }
    auto t1 = std::chrono::steady_clock::now();
    double secs = std::chrono::duration<double>(t1 - t0).count();
    double us = secs * 1e6 / static_cast<double>(boards.size());
    double us_won = wins > 0 ? (won_ns / 1000.0) / static_cast<double>(wins) : 0.0;

    std::printf("[cpp_deterministic] %zu boards (%d won) in %.2fms (%.2f us/board, %.2f us/won)\n",
                boards.size(), wins, secs * 1000.0, us, us_won);
    return 0;
}
