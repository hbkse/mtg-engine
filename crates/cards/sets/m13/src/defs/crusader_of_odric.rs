use crate::helpers::*;
use crate::ids::CRUSADER_OF_ODRIC;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};

// Crusader of Odric: Crusader of Odric's power and toughness are each equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRUSADER_OF_ODRIC,
        "Crusader of Odric",
        "{2}{W}",
        &["Human", "Soldier"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::Count,
            },
            toughness: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::Count,
            },
        },
    ))
}
