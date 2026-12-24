use crate::ids::TITANIAS_CHOSEN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Titania's Chosen: Whenever a player casts a green spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TITANIAS_CHOSEN,
        "Titania's Chosen",
        "{2}{G}",
        &["Elf", "Archer"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Green)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a player casts a green spell, put a +1/+1 counter on this creature."),
    )
}
