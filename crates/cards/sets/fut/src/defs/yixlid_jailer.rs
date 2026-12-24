use crate::ids::YIXLID_JAILER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Yixlid Jailer: Cards in graveyards lose all abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YIXLID_JAILER,
        "Yixlid Jailer",
        "{1}{B}",
        &["Zombie", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::card_in_graveyard(),
        changes: CharacteristicChanges {
            lose_all_abilities: true,
            ..Default::default()
        },
    }))
}
