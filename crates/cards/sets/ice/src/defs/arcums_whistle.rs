use crate::helpers::ice_age::only_if;
use crate::helpers::*;
use crate::ids::ARCUMS_WHISTLE;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Arcum's Whistle: {3}, {T}: Choose target non-Wall creature the active player has controlled continuously since the beginning of the turn. That player may pay {X}, where X is that creature's mana value. If they don't pay, the creature attacks this turn if able, and at the beginning of the next end step, destroy it if it didn't attack this turn. Activate only before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARCUMS_WHISTLE,"Arcum's Whistle","{3}")
.with_ability(
// Rules 302.6 / 506.8a / 508.1d.
only_if(Ability::activated(vec![mana("{3}"), Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().not_subtype("Wall").controlled_by(ControllerFilter::ActivePlayer).controlled_since_turn_began(true))], Effect::PayOrElse { payer: PlayerRef::ActivePlayer, cost: ResolutionCost::ManaAmount { amount: Amount::Quantity { of: Objects::Target(0), what: Quantity::ManaValue } }, then: None, otherwise: Some(Box::new(Effect::seq(vec![Effect::restrict(Objects::Target(0), Restriction::attacks_this_turn_if_able()), at_next_end_step(Effect::when(Condition::Matches { what: Objects::Target(0), filter: ObjectFilter::permanent().with(Predicate::Not(Box::new(Predicate::AttackedThisTurn))) }, Effect::Destroy(Objects::Target(0))))]))) }), Condition::BeforeAttackersDeclared).with_text("{3}, {T}: Choose target non-Wall creature the active player has controlled continuously since the beginning of the turn. That player may pay {X}, where X is that creature's mana value. If they don't pay, the creature attacks this turn if able, and at the beginning of the next end step, destroy it if it didn't attack this turn. Activate only before attackers are declared."))
}
