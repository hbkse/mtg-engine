use crate::helpers::*;
use crate::ids::SUBVERSION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Subversion: At the beginning of your upkeep, each opponent loses 1 life. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SUBVERSION, "Subversion", "{3}{B}{B}")
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::seq(vec![lose(1, PlayerRef::EachOpponent).named("lost"), Effect::GainLife { player: PlayerRef::Controller, amount: Amount::named("lost") }])).with_text("At the beginning of your upkeep, each opponent loses 1 life. You gain life equal to the life lost this way."))
}
