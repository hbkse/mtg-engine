use crate::helpers::*;
use crate::ids::COALITION_FLAG;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Coalition Flag: Enchant creature you control
// Enchanted creature is a Flagbearer.
// While an opponent is choosing targets as part of casting a spell they control or activating an ability they control, that player must choose at least one Flagbearer on the battlefield if able.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        COALITION_FLAG,
        "Coalition Flag",
        "{W}",
        ObjectFilter::creature().you_control(),
    )
    // Rule 205.1a: it loses its other creature types.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_subtypes: Some(vec!["Flagbearer".to_string()]),
            ..Default::default()
        },
    }))
    .with_ability(opponents_must_target_a_flagbearer())
}
