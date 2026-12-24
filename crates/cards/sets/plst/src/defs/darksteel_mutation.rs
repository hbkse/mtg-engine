use crate::helpers::*;
use crate::ids::DARKSTEEL_MUTATION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Darksteel Mutation: Enchant creature
// Enchanted creature is an Insect artifact creature with base power and toughness 0/1 and has indestructible, and it loses all other abilities, card types, and creature types.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DARKSTEEL_MUTATION,
        "Darksteel Mutation",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    // Rule 205.1a: it keeps its supertypes and the subtypes of the card
    // types it still has (another artifact type, say).
    .with_ability(becomes(CharacteristicChanges {
        set_types: Some(vec![CardType::Artifact, CardType::Creature]),
        lose_all_creature_types: true,
        add_subtypes: strings(&["Insect"]),
        set_base_pt: Some((0, 1)),
        lose_all_abilities: true,
        add_abilities: vec![Ability::Keyword(Keyword::Indestructible)],
        ..Default::default()
    }))
}
