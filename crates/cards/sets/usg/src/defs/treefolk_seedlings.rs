use crate::helpers::*;
use crate::ids::TREEFOLK_SEEDLINGS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Treefolk Seedlings: Treefolk Seedlings's toughness is equal to the number of Forests you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREEFOLK_SEEDLINGS,
        "Treefolk Seedlings",
        "{2}{G}",
        &["Treefolk"],
        2,
        0,
    )
    .star_pt(false, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Fixed(2),
            toughness: count(ObjectFilter::permanent().subtype("Forest").you_control()),
        },
    ))
}
