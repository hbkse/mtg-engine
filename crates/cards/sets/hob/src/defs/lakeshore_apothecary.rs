use crate::ids::LAKESHORE_APOTHECARY;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lakeshore Apothecary: Vigilance
// Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAKESHORE_APOTHECARY,
        "Lakeshore Apothecary",
        "{1}{U}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever you draw your second card each turn, put a +1/+1 counter on this creature.",
        ),
    )
}
