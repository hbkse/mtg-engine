use crate::helpers::*;
use crate::ids::LOTUS_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};

// Lotus Guardian: Flying
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOTUS_GUARDIAN, "Lotus Guardian", "{7}", &["Dragon"], 4, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
