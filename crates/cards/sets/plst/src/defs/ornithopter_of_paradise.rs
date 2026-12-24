use crate::helpers::*;
use crate::ids::ORNITHOPTER_OF_PARADISE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};

// Ornithopter of Paradise: Flying
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORNITHOPTER_OF_PARADISE,
        "Ornithopter of Paradise",
        "{2}",
        &["Thopter"],
        0,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
