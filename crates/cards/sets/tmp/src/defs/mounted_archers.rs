use crate::helpers::*;
use crate::ids::MOUNTED_ARCHERS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Mounted Archers: Reach (This creature can block creatures with flying.)
// {W}: This creature can block an additional creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOUNTED_ARCHERS,
        "Mounted Archers",
        "{3}{W}",
        &["Human", "Soldier", "Archer"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::block_additional(1)),
        )
        .with_text("{W}: This creature can block an additional creature this turn."),
    )
}
