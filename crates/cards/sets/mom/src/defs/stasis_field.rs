use crate::helpers::*;
use crate::ids::STASIS_FIELD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Stasis Field: Enchant creature
// Enchanted creature has base power and toughness 0/2, has defender, and loses all other abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STASIS_FIELD,
        "Stasis Field",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(becomes(CharacteristicChanges {
        set_base_pt: Some((0, 2)),
        lose_all_abilities: true,
        add_abilities: vec![Ability::Keyword(Keyword::Defender)],
        ..Default::default()
    }))
}
