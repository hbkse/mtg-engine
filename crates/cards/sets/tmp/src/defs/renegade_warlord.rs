use crate::ids::RENEGADE_WARLORD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Renegade Warlord: First strike
// Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RENEGADE_WARLORD,
        "Renegade Warlord",
        "{4}{R}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().attacking().other()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn."),
    )
}
