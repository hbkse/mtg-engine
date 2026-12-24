use crate::helpers::*;
use crate::ids::MAHA_ITS_FEATHERS_NIGHT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, ResolutionCost};

// Maha, Its Feathers Night: Flying, trample
// Ward—Discard a card.
// Creatures your opponents control have base toughness 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAHA_ITS_FEATHERS_NIGHT,
        "Maha, Its Feathers Night",
        "{3}{B}{B}",
        &["Elemental", "Bird"],
        6,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(Ability::ward_with(
        ResolutionCost::Discard { count: 1 },
        "Discard a card.",
    ))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: opponents_creatures(),
        changes: CharacteristicChanges {
            set_base_toughness: Some(1),
            ..Default::default()
        },
    }))
}
