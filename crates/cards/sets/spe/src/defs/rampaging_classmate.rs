use crate::helpers::*;
use crate::ids::RAMPAGING_CLASSMATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rampaging Classmate: Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPAGING_CLASSMATE,
        "Rampaging Classmate",
        "{2}{R}",
        &["Lizard", "Berserker"],
        3,
        2,
    )
    .with_ability(
        // Rule 608.2h: the number is counted as the ability resolves.
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: count(ObjectFilter::creature().attacking().other()),
            toughness: Amount::Fixed(0),
        })
        .with_text("Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking creature."),
    )
}
