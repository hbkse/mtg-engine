use crate::ids::KUDO_KING_AMONG_BEARS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Kudo, King Among Bears: Other creatures have base power and toughness 2/2 and are Bears in addition to their other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KUDO_KING_AMONG_BEARS,
        "Kudo, King Among Bears",
        "{G}{W}",
        &["Bear"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::creature().other(),
        changes: CharacteristicChanges {
            set_base_pt: Some((2, 2)),
            add_subtypes: vec!["Bear".into()],
            ..Default::default()
        },
    }))
}
