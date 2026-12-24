use crate::ids::ONEIROPHAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Oneirophage: Flying
// Whenever you draw a card, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ONEIROPHAGE,
        "Oneirophage",
        "{3}{U}",
        &["Squid", "Illusion"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on this creature."),
    )
}
