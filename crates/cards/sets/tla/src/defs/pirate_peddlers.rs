use crate::ids::PIRATE_PEDDLERS;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Pirate Peddlers: Deathtouch
// Whenever you sacrifice another permanent, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIRATE_PEDDLERS,
        "Pirate Peddlers",
        "{2}{B}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control().other()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever you sacrifice another permanent, put a +1/+1 counter on this creature.",
        ),
    )
}
