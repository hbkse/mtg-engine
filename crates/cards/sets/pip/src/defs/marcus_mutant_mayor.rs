use crate::helpers::*;
use crate::ids::MARCUS_MUTANT_MAYOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Marcus, Mutant Mayor: Vigilance, trample
// Whenever a creature you control deals combat damage to a player, draw a card if that creature has a +1/+1 counter on it. If it doesn't, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARCUS_MUTANT_MAYOR, "Marcus, Mutant Mayor", "{3}{G}{U}", &["Mutant", "Advisor"], 4, 4).legendary().with_keywords(&[Keyword::Vigilance, Keyword::Trample]).with_ability(Ability::triggered(Trigger::deals_damage(creatures_you_control(), Some(true), DamageRecipient::Player(Who::Any)), vec![], Effect::if_else(Condition::Matches { what: Objects::Triggering, filter: ObjectFilter::permanent().with_counter(CounterKind::PlusOnePlusOne) }, Effect::draw(1), plus_one_counter_on(Objects::Triggering))).with_text("Whenever a creature you control deals combat damage to a player, draw a card if that creature has a +1/+1 counter on it. If it doesn't, put a +1/+1 counter on it."))
}
