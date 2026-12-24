use crate::helpers::*;
use crate::ids::DIRTY_WERERAT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Dirty Wererat: {B}, Discard a card: Regenerate this creature.
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +2/+2 and can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIRTY_WERERAT,
        "Dirty Wererat",
        "{3}{B}",
        &["Human", "Rat", "Minion"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::DiscardCard],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{B}, Discard a card: Regenerate this creature."),
    )
    .with_ability(threshold_pump(2, 2))
    .with_ability(threshold_cant_block())
}
