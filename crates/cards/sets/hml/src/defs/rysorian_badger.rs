use crate::ids::RYSORIAN_BADGER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Rysorian Badger: Whenever this creature attacks and isn't blocked, you may exile up to two target creature cards from defending player's graveyard. If you do, you gain 1 life for each card exiled this way and this creature assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RYSORIAN_BADGER,"Rysorian Badger","{2}{G}",&["Badger"],2,2)
.with_ability(Ability::triggered(Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()), vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature).owned_by(ControllerFilter::DefendingPlayer)).up_to(Amount::Fixed(2))], Effect::Optional { effect: Box::new(Effect::seq(vec![Effect::exile(Objects::EachTarget).named("exiled"), Effect::when(Condition::AmountAtLeast { amount: Amount::named("exiled"), n: 1 }, Effect::seq(vec![Effect::GainLife { player: PlayerRef::Controller, amount: Amount::named("exiled") }, Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage)]))])) }).with_text("Whenever this creature attacks and isn't blocked, you may exile up to two target creature cards from defending player's graveyard. If you do, you gain 1 life for each card exiled this way and this creature assigns no combat damage this turn."))
}
