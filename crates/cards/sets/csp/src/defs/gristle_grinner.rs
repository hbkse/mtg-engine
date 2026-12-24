use crate::ids::GRISTLE_GRINNER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gristle Grinner: Whenever a creature dies, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRISTLE_GRINNER,
        "Gristle Grinner",
        "{4}{B}",
        &["Zombie"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Whenever a creature dies, this creature gets +2/+2 until end of turn."),
    )
}
