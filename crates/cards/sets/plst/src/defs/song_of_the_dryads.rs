use crate::ids::SONG_OF_THE_DRYADS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Song of the Dryads: Enchant permanent
// Enchanted permanent is a colorless Forest land.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SONG_OF_THE_DRYADS,
        "Song of the Dryads",
        "{2}{G}",
        ObjectFilter::permanent(),
    )
    .with_ability(Ability::Static(
        // Rule 305.7: its land type is set to a basic one, so it loses the
        // abilities of its rules text and has "{T}: Add {G}".
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_types: Some(vec![CardType::Land]),
                set_subtypes: Some(vec!["Forest".into()]),
                set_colors: Some(vec![]),
                ..Default::default()
            },
        },
    ))
}
