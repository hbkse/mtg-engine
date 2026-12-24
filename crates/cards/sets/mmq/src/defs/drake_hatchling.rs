use crate::helpers::*;
use crate::ids::DRAKE_HATCHLING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Drake Hatchling: Flying
// {U}: This creature gets +1/+0 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAKE_HATCHLING,
        "Drake Hatchling",
        "{2}{U}",
        &["Drake"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated_once_per_turn(
            vec![mana("{U}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text(
            "{U}: This creature gets +1/+0 until end of turn. Activate only once each turn.",
        ),
    )
}
