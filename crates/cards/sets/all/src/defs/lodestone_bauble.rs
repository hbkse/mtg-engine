use crate::helpers::ice_age::draw_next_upkeep;
use crate::helpers::*;
use crate::ids::LODESTONE_BAUBLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec, Together};

// Lodestone Bauble: {1}, {T}, Sacrifice this artifact: Put up to four target basic land cards from a player's graveyard on top of their library in any order. That player draws a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LODESTONE_BAUBLE,"Lodestone Bauble","{0}")
.with_ability(
// Rule 603.7c: whose graveyard it was is fixed before the cards move.
Ability::activated(vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Land).supertype(Supertype::Basic)).up_to(Amount::Fixed(4)).together(Together::SameOwner)], Effect::seq(vec![Effect::if_else(Condition::AmountEquals { amount: Amount::TargetsChosen, n: 0 }, Effect::ChoiceOf(vec![draw_next_upkeep().worded("You draw a card at the beginning of the next turn's upkeep"), Effect::delayed(DelayedAt::NextUpkeep, Effect::DrawCards { player: PlayerRef::EachOpponent, count: Amount::Fixed(1) }).worded("Your opponent draws a card at the beginning of the next turn's upkeep")]), Effect::ForEachPlayer { players: PlayerRef::EachPlayer, effect: Box::new(Effect::when(one_exists(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer).among(Objects::EachTarget)), Effect::delayed(DelayedAt::NextUpkeep, Effect::DrawCards { player: PlayerRef::ThatPlayer, count: Amount::Fixed(1) }))) }), Effect::PutIntoLibrary { what: Objects::EachTarget, position: LibraryPosition::TopInAnyOrder }])).with_text("{1}, {T}, Sacrifice this artifact: Put up to four target basic land cards from a player's graveyard on top of their library in any order. That player draws a card at the beginning of the next turn's upkeep."))
}
