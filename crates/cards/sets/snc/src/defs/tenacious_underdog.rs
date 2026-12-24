use crate::ids::TENACIOUS_UNDERDOG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Tenacious Underdog: Blitz—{2}{B}{B}, Pay 2 life. (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
// You may cast this card from your graveyard using its blitz ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENACIOUS_UNDERDOG,
        "Tenacious Underdog",
        "{1}{B}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .blitz_with("{2}{B}{B}", vec![Cost::PayLife(2)])
    .with_ability(Ability::blitz_from_graveyard())
}
