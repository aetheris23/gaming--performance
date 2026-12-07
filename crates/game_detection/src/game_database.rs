//! Game database for known game executables.

use std::collections::HashSet;
use once_cell::sync::Lazy;

/// Game database containing known game process names.
pub struct GameDatabase {
    known_games: HashSet<String>,
    known_publishers: HashSet<String>,
}

impl GameDatabase {
    /// Create a new game database with built-in known games.
    pub fn new() -> Self {
        let mut known_games = HashSet::new();
        let mut known_publishers = HashSet::new();

        // Add known game executables (lowercase for case-insensitive matching)
        for game in KNOWN_GAME_EXECUTABLES {
            known_games.insert(game.to_lowercase());
        }

        // Add known publisher directories
        for publisher in KNOWN_PUBLISHER_PATHS {
            known_publishers.insert(publisher.to_lowercase());
        }

        Self {
            known_games,
            known_publishers,
        }
    }

    /// Check if a process name is a known game.
    pub fn is_known_game(&self, process_name: &str) -> bool {
        self.known_games.contains(&process_name.to_lowercase())
    }

    /// Check if an executable path is from a known game publisher.
    pub fn is_known_publisher_path(&self, path: &str) -> bool {
        let path_lower = path.to_lowercase();
        self.known_publishers.iter().any(|p| path_lower.contains(p))
    }

    /// Add a custom game executable to the database.
    pub fn add_game(&mut self, executable_name: &str) {
        self.known_games.insert(executable_name.to_lowercase());
    }

    /// Add a custom publisher path.
    pub fn add_publisher_path(&mut self, path: &str) {
        self.known_publishers.insert(path.to_lowercase());
    }

    /// Get all known games.
    pub fn known_games(&self) -> &HashSet<String> {
        &self.known_games
    }
}

impl Default for GameDatabase {
    fn default() -> Self {
        Self::new()
    }
}

/// Known game executables (process names).
const KNOWN_GAME_EXECUTABLES: &[&str] = &[
    // Riot Games
    "league of legends.exe",
    "lolclient.exe",
    "valorant.exe",
    "valorant-win64-shipping.exe",
    "riotclient.exe",
    "riotclientservices.exe",
    "leagueclient.exe",
    "leagueclientux.exe",

    // Valve/Steam
    "steam.exe",
    "gameoverlayui.exe",
    "steamwebhelper.exe",

    // Blizzard/Battle.net
    "battle.net.exe",
    "agent.exe",
    "wow.exe",
    "wow-64.exe",
    "diablo iii.exe",
    "diablo iv.exe",
    "overwatch.exe",
    "hearthstone.exe",
    "heroesofthestorm.exe",
    "sc2.exe",

    // Epic Games
    "epicgameslauncher.exe",
    "fortniteclient-win64-shipping.exe",
    "fortniteclient-win64-shipping_eac.exe",
    "fortniteclient-win64-shipping_be.exe",

    // EA/Origin
    "origin.exe",
    "eaapp.exe",
    "bf1.exe",
    "bfv.exe",
    "bf2042.exe",
    "apex.exe",
    "titanfall2.exe",
    "mass effect legendary edition.exe",

    // Ubisoft
    "ubisoftconnect.exe",
    "upc.exe",
    "far cry 6.exe",
    "assassinscreedvalhalla.exe",
    "watch_dogs2.exe",
    "rainbow six siege.exe",

    // Microsoft/Xbox
    "gamingServices.exe",
    "gamingServicesNet.exe",
    "xboxapp.exe",
    "gamebar.exe",
    "microsoftedge.exe", // For cloud gaming

    // GOG
    "galaxyclient.exe",
    "goggalaxy.exe",

    // Popular Games
    "minecraft.exe",
    "minecraftlauncher.exe",
    "javaw.exe", // Minecraft Java
    "robloxplayerbeta.exe",
    "robloxplayerlauncher.exe",
    "among us.exe",
    "fall guys client.exe",
    "rocketleague.exe",
    "cs2.exe",
    "csgo.exe",
    "dota2.exe",
    "tf2.exe",
    "gmod.exe",
    "rust.exe",
    "ark.exe",
    "valheim.exe",
    "terraria.exe",
    "stardew valley.exe",
    "hades.exe",
    "elden ring.exe",
    "sekiro.exe",
    "dark souls iii.exe",
    "cyberpunk2077.exe",
    "witcher3.exe",
    "rdr2.exe",
    "gta5.exe",
    "fivem.exe",
    "redm.exe",

    // Emulators
    "pcsx2.exe",
    "ppsspp.exe",
    "rpcs3.exe",
    "dolphin.exe",
    "cemu.exe",
    "ryujinx.exe",
    "yuzu.exe",
    "citra.exe",
    "melonds.exe",
    "desmume.exe",
    "retroarch.exe",

    // Android Emulators
    "bluestacks.exe",
    "hd-player.exe", // Nox
    "ldplayer.exe",
    "memu.exe",
    "nox.exe",

    // Others
    "wallpaper64.exe", // Wallpaper Engine
    "obs64.exe",
    "obs32.exe",
    "streamlabs obs.exe",
];

/// Known publisher installation paths.
const KNOWN_PUBLISHER_PATHS: &[&str] = &[
    "\\steam\\steamapps\\common\\",
    "\\epic games\\",
    "\\riot games\\",
    "\\battle.net\\",
    "\\origin games\\",
    "\\ea games\\",
    "\\ubisoft\\",
    "\\ubisoft game launcher\\",
    "\\gog galaxy\\",
    "\\gog games\\",
    "\\xbox games\\",
    "\\windowsapps\\",
    "\\program files\\steam\\",
    "\\program files (x86)\\steam\\",
    "\\program files\\epic games\\",
    "\\program files (x86)\\epic games\\",
    "\\program files\\riot games\\",
    "\\program files (x86)\\riot games\\",
    "\\program files\\battle.net\\",
    "\\program files (x86)\\battle.net\\",
    "\\program files\\origin games\\",
    "\\program files (x86)\\origin games\\",
    "\\program files\\ubisoft\\",
    "\\program files (x86)\\ubisoft\\",
    "\\program files\\gog galaxy\\",
    "\\program files (x86)\\gog galaxy\\",
    "\\program files\\xbox games\\",
    "\\program files (x86)\\xbox games\\",
];

/// Global game database instance.
static GAME_DATABASE: Lazy<GameDatabase> = Lazy::new(GameDatabase::new);

/// Get the global game database.
pub fn global_database() -> &'static GameDatabase {
    &GAME_DATABASE
}