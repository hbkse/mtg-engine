use crate::helpers::*;
use crate::ids::MINDWHISKER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Mindwhisker: At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// Threshold — As long as there are seven or more cards in your graveyard, creatures your opponents control get -1/-0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINDWHISKER,
        "Mindwhisker",
        "{2}{U}",
        &["Rat", "Wizard"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], Effect::surveil(1))
            .with_text("At the beginning of your upkeep, surveil 1."),
    )
    .with_ability(self_static(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: opponents_creatures(),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(0),
        },
    ))
}
