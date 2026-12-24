use crate::helpers::*;
use crate::ids::CALL_TO_SERVE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Call to Serve: Enchant nonblack creature
// Enchanted creature gets +1/+2, has flying, and is an Angel in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CALL_TO_SERVE,
        "Call to Serve",
        "{1}{W}",
        ObjectFilter::creature().not_color(Color::Black),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(becomes(CharacteristicChanges {
        add_subtypes: vec!["Angel".to_string()],
        ..Default::default()
    }))
}
