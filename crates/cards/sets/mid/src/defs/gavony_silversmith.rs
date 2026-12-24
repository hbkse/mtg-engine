use crate::helpers::*;
use crate::ids::GAVONY_SILVERSMITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::TargetSpec;

// Gavony Silversmith: When this creature enters, put a +1/+1 counter on each of up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GAVONY_SILVERSMITH,
        "Gavony Silversmith",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text(
            "When this creature enters, put a +1/+1 counter on each of up to two target creatures.",
        ),
    )
}
