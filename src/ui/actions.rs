//! UI intent definitions returned by screen renderers.

use crate::state::{EggConversionKind, ExpeditionPriority};

#[derive(Debug, Clone)]
pub enum UiAction {
    StartNewGame,
    ContinueGame,
    ContinueOpening,
    BuildOpeningRoom,
    ResolveOpeningClient,
    QuitGame,
    /// Leave a running campaign for the main menu. Saves on the way out.
    ReturnToMainMenu,
    SaveGame,
    OpenGuildHallManagement,
    OpenContractDesk,
    OpenTownManagement,
    OpenHatcheryManagement,
    OpenJournal,
    ShowRelicArchivePage(usize),
    ShowHatcheryInventoryPage(usize),
    EggOutcome(usize),
    ShowJournalPage(usize),
    OpenExpeditionPlanning,
    OpenMonsterProfile(String),
    SelectContractRequest(String),
    AssignMonsterToGuest(String, String),
    ClearGuestAssignment(String),
    DeclineContract(String),
    SelectChamberEgg(String),
    SelectHatchReplacementSpecies(String),
    SelectHatchReplacement(String, String, String),
    ReturnToTownOverview,
    SelectGuildRoom(String),
    SelectTownBuilding(String),
    SelectTownBuildingGroup(String),
    SelectExpeditionFloor(String),
    SelectExpeditionMission(String),
    SetExpeditionPriority(ExpeditionPriority),
    /// Page the roster card grid on whichever screen is showing one. Both the
    /// Expedition Desk and the Contract Desk carry their own page, so the active
    /// phase decides which one this moves.
    ToggleTownHelp,
    ToggleInspection,
    ShowRosterPage(usize),
    CloseSettings,
    /// Open the shared Escape menu (header Menu buttons).
    OpenMenu,
    /// Open the shared settings page (volume, fullscreen).
    OpenSharedSettings,
    SetResolution(String),
    AssignMonsterToRoom(String, String),
    AssignMonsterToExpedition(String, String),
    AssignMonsterToRest(String),
    AssignMonsterToIdle(String),
    ReleaseMonster(String),
    PurchaseBuilding(String),
    PayDebtNow,
    HatchSelectedEgg(String, Option<String>),
    ReplaceMonsterWithEgg(String, Option<String>, String),
    ConvertEgg(String, EggConversionKind),
    ContinueAfterHatch,
    ResolveDay,
    ContinueAfterResults,
    ContinueTheHall,
    OpenCredits,
    ReturnToEnding,
}
