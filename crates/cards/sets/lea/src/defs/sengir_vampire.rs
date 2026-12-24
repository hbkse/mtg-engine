use crate::ids::SENGIR_VAMPIRE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sengir Vampire: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENGIR_VAMPIRE,
        "Sengir Vampire",
        "{3}{B}{B}",
        &["Vampire"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().damaged_by_source()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this creature."),
    )
}
