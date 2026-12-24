use crate::ids::GLADE_GNARR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Glade Gnarr: Whenever a player casts a blue spell, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLADE_GNARR, "Glade Gnarr", "{5}{G}", &["Beast"], 4, 4).with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Blue)),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text(
            "Whenever a player casts a blue spell, this creature gets +2/+2 until end of turn.",
        ),
    )
}
