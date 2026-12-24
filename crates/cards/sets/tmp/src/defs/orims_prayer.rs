use crate::helpers::*;
use crate::ids::ORIMS_PRAYER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Orim's Prayer: Whenever one or more creatures attack you, you gain 1 life for each attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ORIMS_PRAYER, "Orim's Prayer", "{1}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::AttacksPlayer {
                attacker: Who::Any,
                defender: Who::You,
            },
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(ObjectFilter::creature().attacking()),
            },
        )
        .with_text("Whenever one or more creatures attack you, you gain 1 life for each attacking creature."),
    )
}
