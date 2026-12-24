use crate::helpers::*;
use crate::ids::PUTRID_PALS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Putrid Pals: Deathtouch
// Disappear — This creature enters with two +1/+1 counters on it if a permanent left the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PUTRID_PALS,
        "Putrid Pals",
        "{2}{B/G}{B/G}",
        &["Human", "Ooze", "Mutant"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: 2.into(),
        condition: Some(disappear()),
    }))
}
