use crate::ids::WORLDSOUL_COLOSSUS;
use mtg_engine_core::ability::{Ability, Keyword::Convoke, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Worldsoul Colossus: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// This creature enters with X +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORLDSOUL_COLOSSUS,
        "Worldsoul Colossus",
        "{X}{G}{W}",
        &["Elemental"],
        0,
        0,
    )
    .with_keywords(&[Convoke])
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
}
