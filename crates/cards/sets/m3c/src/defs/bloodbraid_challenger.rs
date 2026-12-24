use crate::ids::BLOODBRAID_CHALLENGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Bloodbraid Challenger: Cascade
// Haste
// Escape—{3}{R}{G}, Exile three other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODBRAID_CHALLENGER,
        "Bloodbraid Challenger",
        "{3}{R}{G}",
        &["Elf", "Berserker"],
        4,
        3,
    )
    .with_ability(Ability::cascade())
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::escape("{3}{R}{G}", 3))
}
