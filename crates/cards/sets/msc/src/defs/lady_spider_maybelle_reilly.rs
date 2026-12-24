use crate::helpers::*;
use crate::ids::LADY_SPIDER_MAYBELLE_REILLY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lady Spider, Maybelle Reilly: Reach
// Whenever you discard a card, put a +1/+1 counter on target Spider you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LADY_SPIDER_MAYBELLE_REILLY,
        "Lady Spider, Maybelle Reilly",
        "{1}{R}",
        &["Spider", "Human", "Hero"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Spider").you_control(),
            )],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text(
            "Whenever you discard a card, put a +1/+1 counter on target Spider you control.",
        ),
    )
}
