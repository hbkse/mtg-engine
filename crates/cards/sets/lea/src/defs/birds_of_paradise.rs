use crate::helpers::*;
use crate::ids::BIRDS_OF_PARADISE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Birds of Paradise: Flying
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIRDS_OF_PARADISE,
        "Birds of Paradise",
        "{G}",
        &["Bird"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
