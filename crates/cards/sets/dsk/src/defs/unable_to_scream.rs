use crate::helpers::*;
use crate::ids::UNABLE_TO_SCREAM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Unable to Scream: Enchant creature
// Enchanted creature loses all abilities and is a Toy artifact creature with base power and toughness 0/2 in addition to its other types.
// As long as enchanted creature is face down, it can't be turned face up.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UNABLE_TO_SCREAM,
        "Unable to Scream",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(becomes(CharacteristicChanges {
        add_types: vec![Artifact, Creature],
        add_subtypes: strings(&["Toy"]),
        lose_all_abilities: true,
        set_base_pt: Some((0, 2)),
        ..Default::default()
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached().face_down(true),
        restriction: Restriction::CantBeTurnedFaceUp,
    }))
}
