use crate::helpers::*;
use crate::ids::CHAINER_DEMENTIA_MASTER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chainer, Dementia Master: All Nightmares get +1/+1.
// {B}{B}{B}, Pay 3 life: Put target creature card from a graveyard onto the battlefield under your control. That creature is black and is a Nightmare in addition to its other creature types.
// When Chainer leaves the battlefield, exile all Nightmares.
pub fn card() -> CardDefinition {
    let nightmares = || ObjectFilter::permanent().subtype("Nightmare");
    CardDefinition::creature(CHAINER_DEMENTIA_MASTER, "Chainer, Dementia Master", "{3}{B}{B}", &["Human", "Minion"], 3, 3)
    .legendary()
    .with_ability(Ability::anthem(nightmares().with_type(CardType::Creature), 1, 1))
    .with_ability(Ability::activated(vec![mana("{B}{B}{B}"), Cost::PayLife(3)], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature))], Effect::seq(vec![
  // Rule 611.2e: a black Nightmare as it enters.
  Effect::EntersWith { what: Objects::Target(0), changes: CharacteristicChanges { set_colors: Some(vec![Color::Black]), add_subtypes: strings(&["Nightmare"]), ..Default::default() } },
  Effect::put_onto_battlefield(Objects::Target(0)),
  ])).with_text("{B}{B}{B}, Pay 3 life: Put target creature card from a graveyard onto the battlefield under your control. That creature is black and is a Nightmare in addition to its other creature types."))
    .with_ability(Ability::triggered(Trigger::this_leaves(), vec![], Effect::exile(Objects::Matching(nightmares()))).with_text("When Chainer leaves the battlefield, exile all Nightmares."))
}
