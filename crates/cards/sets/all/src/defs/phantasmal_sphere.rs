use crate::helpers::*;
use crate::ids::PHANTASMAL_SPHERE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Phantasmal Sphere: Flying
// At the beginning of your upkeep, put a +1/+1 counter on this creature, then sacrifice this creature unless you pay {1} for each +1/+1 counter on it.
// When this creature leaves the battlefield, target opponent creates an X/X blue Orb creature token with flying, where X is the number of +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    let counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(PHANTASMAL_SPHERE,"Phantasmal Sphere","{1}{U}",&["Illusion"],0,1)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::seq(vec![plus_one(Objects::This, 1), Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::ManaAmount { amount: counters() }, then: None, otherwise: Some(Box::new(Effect::sacrifice(Objects::This))) }])).with_text("At the beginning of your upkeep, put a +1/+1 counter on this creature, then sacrifice this creature unless you pay {1} for each +1/+1 counter on it."))
.with_ability(
// No Scryfall token set prints this Orb. Rule 603.10a: the counters it
// left with.
Ability::triggered(Trigger::this_leaves(), vec![TargetSpec::opponent()], Effect::sized_tokens_for(PlayerRef::Target(0), CardDefinition::creature_token("Orb", &[Color::Blue], &["Orb"], 0, 0).with_keywords(&[Keyword::Flying]), Amount::Fixed(1), counters())).with_text("When this creature leaves the battlefield, target opponent creates an X/X blue Orb creature token with flying, where X is the number of +1/+1 counters on this creature."))
}
