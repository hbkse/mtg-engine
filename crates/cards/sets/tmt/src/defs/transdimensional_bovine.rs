use crate::helpers::*;
use crate::ids::TRANSDIMENSIONAL_BOVINE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Transdimensional Bovine: Flying
// {T}: Add two mana of any one color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRANSDIMENSIONAL_BOVINE,
        "Transdimensional Bovine",
        "{2}{G}",
        &["Ox", "Avatar"],
        0,
        4,
    )
    .with_keywords(&[Flying])
    // Rule 605.1a: no target, and it could add mana.
    .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
        options: all_colors(),
        count: 2,
    })))
}
