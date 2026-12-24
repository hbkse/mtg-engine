use crate::helpers::*;
use crate::ids::DEPENDABLE_QUINJET;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Dependable Quinjet: Flying
// {T}: Add one mana of any color.
// Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DEPENDABLE_QUINJET, "Dependable Quinjet", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_keywords(&[Flying])
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(Ability::crew(4))
}
