use crate::helpers::*;
use crate::ids::DRAGON_ENGINE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Dragon Engine: {2}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGON_ENGINE,
        "Dragon Engine",
        "{3}",
        &["Dragon", "Construct"],
        1,
        3,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{2}: This creature gets +1/+0 until end of turn."),
    )
}
