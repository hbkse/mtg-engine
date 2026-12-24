use crate::ids::STORMBOUND_GEIST;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Stormbound Geist: Flying
// This creature can block only creatures with flying.
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMBOUND_GEIST,
        "Stormbound Geist",
        "{1}{U}{U}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::can_block_only(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ),
    }))
    .with_ability(Ability::undying())
}
