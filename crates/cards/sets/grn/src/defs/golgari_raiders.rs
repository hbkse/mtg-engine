use crate::helpers::*;
use crate::ids::GOLGARI_RAIDERS;
use mtg_engine_core::ability::{Ability, Keyword::Haste, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Golgari Raiders: Haste
// Undergrowth — This creature enters with a +1/+1 counter on it for each creature card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLGARI_RAIDERS,
        "Golgari Raiders",
        "{3}{G}",
        &["Elf", "Warrior"],
        0,
        0,
    )
    .with_keywords(&[Haste])
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: undergrowth(),
        condition: None,
    }))
}
