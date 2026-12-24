use crate::helpers::*;
use crate::ids::SHAMBLING_SUIT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;

// Shambling Suit: Shambling Suit's power is equal to the number of artifacts and/or enchantments you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAMBLING_SUIT,
        "Shambling Suit",
        "{3}",
        &["Construct"],
        0,
        3,
    )
    .also_type(CardType::Artifact)
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(artifact_or_enchantment().you_control()),
            toughness: Amount::Fixed(3),
        },
    ))
}
