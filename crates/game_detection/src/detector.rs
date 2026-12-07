//! Game detector implementation.

use super::{GameDetector, ProcessCandidate, WindowInfo};
use gaming_performance_core::{CoreError, CoreResult, types::GameInfo};

impl GameDetector {
    /// Detect games using multiple strategies.
    pub async fn detect_games(&self) -> CoreResult<Vec<GameInfo>> {
        let candidates = self.process_monitor.get_game_candidates().await?;
        let mut games = Vec::new();

        for candidate in candidates {
            if let Some(window) = self.find_window_for_process(candidate.process_id).await? {
                if self.is_likely_game(&candidate, &window).await? {
                    let game_info = self.build_game_info(&candidate, &window).await?;
                    games.push(game_info);
                }
            }
        }

        Ok(games)
    }

    /// Check if a process/window combination is likely a game.
    async fn is_likely_game(&self, candidate: &ProcessCandidate, window: &WindowInfo) -> CoreResult<bool> {
        // Must have a visible window
        if !window.is_visible {
            return Ok(false);
        }

        // Must have reasonable window size
        if window.width < 640 || window.height < 480 {
            return Ok(false);
        }

        // Check database
        if self.game_database.is_known_game(&candidate.process_name) {
            return Ok(true);
        }

        // Check executable path
        if let Some(path) = &candidate.executable_path {
            let path_str = path.to_string_lossy().to_lowercase();
            if path_str.contains("\\steam\\") ||
               path_str.contains("\\epic games\\") ||
               path_str.contains("\\riot games\\") ||
               path_str.contains("\\battle.net\\") ||
               path_str.contains("\\gog galaxy\\") ||
               path_str.contains("\\xbox games\\") ||
               path_str.contains("\\windowsapps\\") {
                return Ok(true);
            }
        }

        // Heuristic: high GPU usage processes (would need GPU monitoring)
        // For now, use CPU usage as proxy
        if candidate.cpu_usage > 10.0 {
            return Ok(true);
        }

        Ok(false)
    }
}