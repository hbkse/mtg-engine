use crate::helpers::*;
use crate::ids::DAWNBRINGER_CHARIOTEERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Dawnbringer Charioteers: Flying, lifelink
// Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNBRINGER_CHARIOTEERS,
        "Dawnbringer Charioteers",
        "{2}{W}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature."),
    )
}
