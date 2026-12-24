use crate::ids::COUNT_NEFARIA;
use mtg_engine_core::ability::{Ability, Keyword, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, EventKind};

// Count Nefaria: This spell costs {3} less to cast if you've sacrificed a permanent this turn.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COUNT_NEFARIA,
        "Count Nefaria",
        "{6}{B}",
        &["Human", "Villain"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::CostsLess {
        amount: 3,
        per: None,
        condition: Some(Condition::happened_this_turn(
            EventFilter::new(EventKind::Sacrificed).by(Who::You),
        )),
    })
    .with_keywords(&[Keyword::Flying])
}
