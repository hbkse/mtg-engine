use crate::helpers::*;
use crate::ids::EARSPLITTING_RATS;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Earsplitting Rats: When this creature enters, each player discards a card.
// Discard a card: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARSPLITTING_RATS,
        "Earsplitting Rats",
        "{3}{B}",
        &["Rat"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            discard_for(1, PlayerRef::EachPlayer),
        )
        .with_text("When this creature enters, each player discards a card."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Discard a card: Regenerate this creature."),
    )
}
