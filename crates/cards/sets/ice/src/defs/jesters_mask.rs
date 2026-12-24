use crate::helpers::*;
use crate::ids::JESTERS_MASK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Jester's Mask: This artifact enters tapped.
// {1}, {T}, Sacrifice this artifact: Target opponent puts the cards from their hand on top of their library. Search that player's library for that many cards. That player puts those cards into their hand, then shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JESTERS_MASK,"Jester's Mask","{5}")
.with_ability(Ability::enters_tapped())
.with_ability(
// The order they go on top in can't matter: the searcher sees the whole library and it's shuffled afterwards.
Ability::activated(vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::opponent()], Effect::seq(vec![Effect::PutIntoLibrary { what: Objects::Matching(ObjectFilter::card_in_hand().controlled_by_target(0)), position: LibraryPosition::Top }.named("put away"), Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::LibraryOf(PlayerRef::Target(0)), filter: ObjectFilter::card_in_library(), min: u32::MAX, max: u32::MAX, destination: CardDestination::Hand, rest: RestDestination::ShuffleLibrary, together: vec![Together::AtMost(Amount::named("put away"))] }])).with_text("{1}, {T}, Sacrifice this artifact: Target opponent puts the cards from their hand on top of their library. Search that player's library for that many cards. That player puts those cards into their hand, then shuffles."))
}
