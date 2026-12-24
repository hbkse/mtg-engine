use crate::helpers::*;
use crate::ids::SKULLSNAP_NUISANCE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Skullsnap Nuisance: Flying
// Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKULLSNAP_NUISANCE,
        "Skullsnap Nuisance",
        "{U}{B}",
        &["Insect", "Skeleton"],
        1,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(eerie(), vec![], Effect::surveil(1))
            .with_text("Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, surveil 1."),
    )
}
