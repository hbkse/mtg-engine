use crate::helpers::*;
use crate::ids::CHLOROPHANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Chlorophant: At the beginning of your upkeep, you may put a +1/+1 counter on this creature.
// Threshold — As long as there are seven or more cards in your graveyard, this creature has "At the beginning of your upkeep, you may put another +1/+1 counter on this creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHLOROPHANT,
        "Chlorophant",
        "{G}{G}{G}",
        &["Elemental"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            may(plus_one_counter(Objects::This)),
        )
        .with_text(
            "At the beginning of your upkeep, you may put a +1/+1 counter on this creature.",
        ),
    )
    .with_ability(threshold_has(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            may(plus_one_counter(Objects::This)),
        )
        .with_text(
            "At the beginning of your upkeep, you may put another +1/+1 counter on this creature.",
        ),
    ))
}
