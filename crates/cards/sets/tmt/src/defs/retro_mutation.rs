use crate::helpers::*;
use crate::ids::RETRO_MUTATION;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Retro-Mutation: Flash
// Enchant creature
// Enchanted creature is a Turtle with base power and toughness 0/1. It can't attack and loses all abilities. (It also loses all other creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        RETRO_MUTATION,
        "Retro-Mutation",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    // Rule 205.1a: the Turtle creature type replaces its other creature
    // types, not its other subtypes.
    .with_ability(becomes(CharacteristicChanges {
        lose_all_creature_types: true,
        add_subtypes: strings(&["Turtle"]),
        set_base_pt: Some((0, 1)),
        lose_all_abilities: true,
        ..Default::default()
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttack,
    }))
}
