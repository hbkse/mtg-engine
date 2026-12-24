use crate::helpers::*;
use crate::ids::FANGREN_FIRSTBORN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Fangren Firstborn: Whenever this creature attacks, put a +1/+1 counter on each attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANGREN_FIRSTBORN,
        "Fangren Firstborn",
        "{1}{G}{G}{G}",
        &["Beast"],
        4,
        2,
    )
    .with_ability(
        Ability::when_attacks(plus_one_counter_on(Objects::Matching(
            ObjectFilter::creature().attacking(),
        )))
        .with_text(
            "Whenever this creature attacks, put a +1/+1 counter on each attacking creature.",
        ),
    )
}
