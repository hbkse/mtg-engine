use crate::helpers::*;
use crate::ids::MOCKINGBIRD_ACE_AGENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Mockingbird, Ace Agent: Double strike
// Whenever you cast a spell that targets a creature you control, put a +1/+1 counter on Mockingbird.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOCKINGBIRD_ACE_AGENT,
        "Mockingbird, Ace Agent",
        "{3}{W}",
        &["Human", "Spy", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().targeting(creatures_you_control())),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you cast a spell that targets a creature you control, put a +1/+1 counter on Mockingbird."),
    )
}
