use crate::helpers::*;
use crate::ids::SPIDER_MAN_NO_MORE;
use mtg_engine_core::ability::{Ability, Keyword::Defender};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Spider-Man No More: Enchant creature
// Enchanted creature is a Citizen with base power and toughness 1/1. It has defender and loses all other abilities. (It also loses all other creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPIDER_MAN_NO_MORE,
        "Spider-Man No More",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    // Rule 205.1a: the Citizen creature type replaces its other creature
    // types; layer 6 removes its abilities before adding defender.
    .with_ability(becomes(CharacteristicChanges {
        lose_all_creature_types: true,
        add_subtypes: strings(&["Citizen"]),
        set_base_pt: Some((1, 1)),
        lose_all_abilities: true,
        add_abilities: vec![Ability::Keyword(Defender)],
        ..Default::default()
    }))
}
