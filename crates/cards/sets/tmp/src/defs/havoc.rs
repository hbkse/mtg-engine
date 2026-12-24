use crate::helpers::*;
use crate::ids::HAVOC;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Havoc: Whenever an opponent casts a white spell, they lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HAVOC, "Havoc", "{1}{R}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().color(Color::White)),
            vec![],
            lose(2, PlayerRef::Triggering),
        )
        .with_text("Whenever an opponent casts a white spell, they lose 2 life."),
    )
}
