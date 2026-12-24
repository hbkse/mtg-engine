use crate::helpers::*;
use crate::ids::BODY_SNATCHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Body Snatcher: When this creature enters, exile it unless you discard a creature card.
// When this creature dies, exile it and return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BODY_SNATCHER, "Body Snatcher", "{2}{B}{B}", &["Phyrexian", "Minion"], 2, 2)
.with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::DiscardMatching { filter: ObjectFilter::card_in_hand().with_type(CardType::Creature) }, then: None, otherwise: Some(Box::new(Effect::exile(Objects::This))) }).with_text("When this creature enters, exile it unless you discard a creature card."))
.with_ability(Ability::triggered(Trigger::this_dies(), vec![TargetSpec::object(creature_card_in_your_graveyard())], Effect::seq(vec![Effect::exile(Objects::This), Effect::PutOntoBattlefield { what: Objects::Target(0), owner_controls: false, under: None, attached_to: None, tapped: false, counters: vec![] }])).with_text("When this creature dies, exile it and return target creature card from your graveyard to the battlefield."))
}
