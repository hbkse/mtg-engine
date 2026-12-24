use crate::helpers::*;
use crate::ids::GENESIS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Genesis: At the beginning of your upkeep, if this creature is in your graveyard, you may pay {2}{G}. If you do, return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GENESIS, "Genesis", "{4}{G}", &["Incarnation"], 4, 4)
    // Rule 113.6k: it works from the graveyard; 603.4: checked again as it
    // resolves.
    .with_ability(Ability::triggered_from_graveyard(Trigger::your_upkeep(), Some(Condition::this_card_in_your_graveyard()), vec![TargetSpec::object(creature_card_in_your_graveyard())], Effect::PayOrElse { payer: PlayerRef::Controller, cost: mana_to_pay("{2}{G}"), then: Some(Box::new(Effect::ReturnToHand(Objects::Target(0)))), otherwise: None }).with_text("At the beginning of your upkeep, if this creature is in your graveyard, you may pay {2}{G}. If you do, return target creature card from your graveyard to your hand."))
}
