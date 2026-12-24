use crate::helpers::*;
use crate::ids::RESTLESS_APPARITION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Restless Apparition: {W/B}{W/B}{W/B}: This creature gets +3/+3 until end of turn.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESTLESS_APPARITION,
        "Restless Apparition",
        "{W/B}{W/B}{W/B}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W/B}{W/B}{W/B}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
            },
        )
        .with_text("{W/B}{W/B}{W/B}: This creature gets +3/+3 until end of turn."),
    )
    .with_ability(Ability::persist())
}
