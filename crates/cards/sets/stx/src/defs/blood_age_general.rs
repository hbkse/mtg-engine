use crate::ids::BLOOD_AGE_GENERAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Blood Age General: {T}: Attacking Spirits get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_AGE_GENERAL,
        "Blood Age General",
        "{1}{R}",
        &["Spirit", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::permanent().subtype("Spirit").attacking()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{T}: Attacking Spirits get +1/+0 until end of turn."),
    )
}
