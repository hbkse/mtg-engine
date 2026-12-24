use crate::ids::DEATH_WATCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, That};
use mtg_engine_core::target::ObjectFilter;

// Death Watch: Enchant creature
// When enchanted creature dies, its controller loses life equal to its power and you gain life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DEATH_WATCH, "Death Watch", "{B}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::ControllerOf(That::Triggering),
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Toughness,
                    },
                },
            ]),
        )
        .with_text("When enchanted creature dies, its controller loses life equal to its power and you gain life equal to its toughness."),
    )
}
