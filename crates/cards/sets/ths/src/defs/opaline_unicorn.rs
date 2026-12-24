use crate::helpers::*;
use crate::ids::OPALINE_UNICORN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Opaline Unicorn: {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OPALINE_UNICORN,
        "Opaline Unicorn",
        "{3}",
        &["Unicorn"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
