use crate::helpers::all_colors;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};

/// A Replicated Ring token: a colorless snow artifact with "{T}: Add one
/// mana of any color."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Replicated Ring", &[])
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
