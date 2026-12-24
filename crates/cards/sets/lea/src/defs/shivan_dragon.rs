use crate::ids::SHIVAN_DRAGON;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaCost;

// Shivan Dragon: Flying. {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIVAN_DRAGON,
        "Shivan Dragon",
        "{4}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{R}").unwrap())],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
