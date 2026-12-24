use crate::ids::GODHEAD_OF_AWE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Godhead of Awe: Flying
// Other creatures have base power and toughness 1/1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GODHEAD_OF_AWE,
        "Godhead of Awe",
        "{W/U}{W/U}{W/U}{W/U}{W/U}",
        &["Spirit", "Avatar"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 613.4b: sets base power and toughness; counters and pumps apply on top.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::creature().other(),
        changes: CharacteristicChanges {
            set_base_pt: Some((1, 1)),
            ..Default::default()
        },
    }))
}
