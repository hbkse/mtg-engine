use crate::ids::SELFLESS_EXORCIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Selfless Exorcist: {T}: Exile target creature card from a graveyard. That card deals damage equal to its power to this creature.
pub fn card() -> CardDefinition {
    let card = || Objects::named("exiled");
    CardDefinition::creature(SELFLESS_EXORCIST, "Selfless Exorcist", "{3}{W}{W}", &["Human", "Cleric"], 3, 4)
    .with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature))], Effect::seq(vec![
  Effect::exile(Objects::Target(0)).named("exiled"),
  Effect::DealDamage { from: card(), to: DamageTo::Each(ObjectFilter::attached_self()), amount: Amount::Quantity { of: card(), what: Quantity::Power } },
  ])).with_text("{T}: Exile target creature card from a graveyard. That card deals damage equal to its power to this creature."))
}
