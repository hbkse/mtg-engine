use crate::ids::GONTIS_MACHINATIONS;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;

// Gonti's Machinations: Whenever you lose life for the first time each turn, you get {E}. (You get an energy counter. Damage causes loss of life.)
// Pay {E}{E}, Sacrifice this enchantment: Each opponent loses 3 life. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GONTIS_MACHINATIONS, "Gonti's Machinations", "{B}")
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::life_lost(Who::You).nth(1)),
                vec![],
                Effect::energy(PlayerRef::Controller, 1),
            )
            .with_text("Whenever you lose life for the first time each turn, you get {E}. (You get an energy counter. Damage causes loss of life.)"),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayEnergy(2), Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::Fixed(3),
                    }.named("life"),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::named("life"),
                    },
                ]),
            )
            .with_text("Pay {E}{E}, Sacrifice this enchantment: Each opponent loses 3 life. You gain life equal to the life lost this way."),
        )
}
