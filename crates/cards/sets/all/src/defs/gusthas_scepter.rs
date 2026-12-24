use crate::ids::GUSTHAS_SCEPTER;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Gustha's Scepter: {T}: Exile a card from your hand face down. You may look at it for as long as it remains exiled.
// {T}: Return a card you own exiled with this artifact to your hand.
// When you lose control of this artifact, put all cards exiled with this artifact into their owner's graveyard.
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::card_in_exile().exiled_with_source();
    CardDefinition::artifact(GUSTHAS_SCEPTER,"Gustha's Scepter","{0}")
.with_ability(Ability::activated(vec![Cost::Tap], vec![], Effect::seq(vec![Effect::choose_objects(PlayerRef::Controller, ObjectFilter::card_in_hand().you_own(), 1).named("chosen"), Effect::ExileFaceDownWithSource(Objects::named("chosen")).named("exiled"), Effect::MayLookWhileExiled { what: Objects::named("exiled"), player: PlayerRef::Controller }])).with_text("{T}: Exile a card from your hand face down. You may look at it for as long as it remains exiled."))
.with_ability(Ability::activated(vec![Cost::Tap], vec![], Effect::seq(vec![Effect::choose_objects(PlayerRef::Controller, exiled().you_own(), 1).named("chosen"), Effect::ReturnToHand(Objects::named("chosen"))])).with_text("{T}: Return a card you own exiled with this artifact to your hand."))
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::this_leaves(), Trigger::On(EventFilter::gains_control(Who::Opponent, Who::You).object(ObjectFilter::attached_self()))]), vec![], Effect::PutIntoGraveyard(Objects::Matching(exiled()))).with_text("When you lose control of this artifact, put all cards exiled with this artifact into their owner's graveyard."))
}
