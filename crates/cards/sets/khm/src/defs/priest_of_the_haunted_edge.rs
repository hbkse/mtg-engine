use crate::helpers::*;
use crate::ids::PRIEST_OF_THE_HAUNTED_EDGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Priest of the Haunted Edge: {T}, Sacrifice this creature: Target creature gets -X/-X until end of turn, where X is the number of snow lands you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let snow_lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .supertype(Supertype::Snow)
                .you_control(),
        )
    };
    CardDefinition::creature(
        PRIEST_OF_THE_HAUNTED_EDGE,
        "Priest of the Haunted Edge",
        "{1}{B}",
        &["Zombie", "Cleric"],
        0,
        4,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(snow_lands()), -1),
                toughness: Amount::Scaled(Box::new(snow_lands()), -1),
            },
        )
        .with_text("{T}, Sacrifice this creature: Target creature gets -X/-X until end of turn, where X is the number of snow lands you control. Activate only as a sorcery."),
    )
}
