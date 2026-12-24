use crate::ids::PARDIC_FIRECAT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Pardic Firecat: Haste
// If this card is in a graveyard, effects from spells named Flame Burst count it as a card named Flame Burst.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARDIC_FIRECAT,
        "Pardic Firecat",
        "{3}{R}",
        &["Elemental", "Cat"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::CountedAsNamed {
        name: "Flame Burst".into(),
    }))
}
