use crate::ids::TENTH_DISTRICT_LEGIONNAIRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tenth District Legionnaire: Haste
// Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature, then scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENTH_DISTRICT_LEGIONNAIRE,
        "Tenth District Legionnaire",
        "{R}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::seq(vec![Effect::plus_one_counters_on_self(1), Effect::scry(1)]),
        )
        .with_text("Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature, then scry 1."),
    )
}
