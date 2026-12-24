use crate::ids::ENSOUL_ARTIFACT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Ensoul Artifact: Enchant artifact
// Enchanted artifact is a creature with base power and toughness 5/5 in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ENSOUL_ARTIFACT,
        "Ensoul Artifact",
        "{1}{U}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Creature],
            set_base_pt: Some((5, 5)),
            ..Default::default()
        },
    }))
}
