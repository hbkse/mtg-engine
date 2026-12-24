use crate::helpers::*;
use crate::ids::CURSE_OF_BOUNTY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Curse of Bounty: Enchant player
// Whenever enchanted player is attacked, untap all nonland permanents you control. Each opponent attacking that player untaps all nonland permanents they control.
pub fn card() -> CardDefinition {
    attacked_player_curse(
        CURSE_OF_BOUNTY,
        "Curse of Bounty",
        "{1}{G}",
        |player| {
            let theirs = match player {
                PlayerRef::Controller => nonland_permanent().you_control(),
                _ => nonland_permanent().controlled_by_that_player(),
            };
            Effect::Untap(Objects::Matching(theirs))
        },
        "Whenever enchanted player is attacked, untap all nonland permanents you control. Each opponent attacking that player untaps all nonland permanents they control.",
    )
}
