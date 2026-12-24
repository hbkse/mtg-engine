use crate::helpers::*;
use crate::ids::MASTER_OF_ETHERIUM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::Predicate;

// Master of Etherium: Master of Etherium's power and toughness are each equal to the number of artifacts you control.
// Other artifact creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_OF_ETHERIUM,
        "Master of Etherium",
        "{2}{U}",
        &["Vedalken", "Wizard"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: artifacts_you_control(),
            toughness: artifacts_you_control(),
        },
    ))
    .with_ability(Ability::anthem(
        creatures_you_control()
            .with(Predicate::Type(vec![CardType::Artifact]))
            .other(),
        1,
        1,
    ))
}
