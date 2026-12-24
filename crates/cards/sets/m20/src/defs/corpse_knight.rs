use crate::helpers::*;
use crate::ids::CORPSE_KNIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Corpse Knight: Whenever another creature you control enters, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORPSE_KNIGHT,
        "Corpse Knight",
        "{W}{B}",
        &["Zombie", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever another creature you control enters, each opponent loses 1 life."),
    )
}
