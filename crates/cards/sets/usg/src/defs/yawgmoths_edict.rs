use crate::helpers::*;
use crate::ids::YAWGMOTHS_EDICT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Yawgmoth's Edict: Whenever an opponent casts a white spell, that player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(YAWGMOTHS_EDICT, "Yawgmoth's Edict", "{1}{B}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().color(Color::White)),
            vec![],
            Effect::seq(vec![lose(1, PlayerRef::Triggering), Effect::gain_life(1)]),
        )
        .with_text("Whenever an opponent casts a white spell, that player loses 1 life and you gain 1 life."),
    )
}
