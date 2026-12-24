use crate::helpers::*;
use crate::ids::AMAZING_ALLIANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};

// Amazing Alliance: Creatures you control get +1/+1.
// Whenever you attack with one or more legendary creatures, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AMAZING_ALLIANCE, "Amazing Alliance", "{1}{W}{W}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Attacked)
                        .object(creatures_you_control().supertype(Supertype::Legendary)),
                ),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever you attack with one or more legendary creatures, you gain that much life."),
        )
}
