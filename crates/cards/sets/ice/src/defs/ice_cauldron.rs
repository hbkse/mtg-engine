use crate::helpers::ice_age::only_if;
use crate::helpers::*;
use crate::ids::ICE_CAULDRON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Condition, Effect, ManaProduce, Objects,
    PlayUntil, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Ice Cauldron: {X}, {T}: You may exile a nonland card from your hand. You may cast that card for as long as it remains exiled. Put a charge counter on this artifact and note the type and amount of mana spent to pay this activation cost. Activate only if there are no charge counters on this artifact.
// {T}, Remove a charge counter from this artifact: Add this artifact's last noted type and amount of mana. Spend this mana only to cast the last card exiled with this artifact.
pub fn card() -> CardDefinition {
    let exiled = || Objects::named("exiled");
    CardDefinition::artifact(ICE_CAULDRON,"Ice Cauldron","{4}")
.with_ability(only_if(Ability::activated(vec![mana("{X}"), Cost::Tap], vec![], Effect::seq(vec![Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::HandOf(PlayerRef::Controller), filter: ObjectFilter::card_in_hand().not_type(CardType::Land), min: 0, max: 1, destination: CardDestination::ExileWithSource, rest: RestDestination::Stay, together: vec![] }.named("exiled"), Effect::when(Condition::AmountAtLeast { amount: Amount::Aggregate { over: exiled(), what: Aggregate::Count }, n: 1 }, Effect::seq(vec![Effect::Remember(exiled()), Effect::MayPlay { what: exiled(), choose: None, until: PlayUntil::WhileExiled, free: false, cast_only: true, terms: Default::default() }])), put_counters(Objects::This, named("charge"), 1), Effect::NoteManaSpent])), Condition::Not(Box::new(Condition::AmountAtLeast { amount: Amount::Quantity { of: Objects::This, what: Quantity::Counters(named("charge")) }, n: 1 }))).with_text("{X}, {T}: You may exile a nonland card from your hand. You may cast that card for as long as it remains exiled. Put a charge counter on this artifact and note the type and amount of mana spent to pay this activation cost. Activate only if there are no charge counters on this artifact."))
.with_ability(
// Rule 607.2e.
mana_ability(vec![Cost::Tap, Cost::RemoveCounters { counter: named("charge"), count: 1 }], Effect::ProduceMana { mana: ManaProduce::NotedTypeAndAmount, restriction: Some(ManaRestriction { spells: Some(ObjectFilter::spell().remembered_by_source()), ..Default::default() }), rider: None, persistent: false }).with_text("{T}, Remove a charge counter from this artifact: Add this artifact's last noted type and amount of mana. Spend this mana only to cast the last card exiled with this artifact."))
}
