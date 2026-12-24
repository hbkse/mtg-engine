use crate::ids::GILDED_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gilded Drake: Flying
// When this creature enters, exchange control of this creature and up to one target creature an opponent controls. If you don't or can't make an exchange, sacrifice this creature. This ability still resolves if its target becomes illegal.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GILDED_DRAKE, "Gilded Drake", "{1}{U}", &["Drake"], 3, 3)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(ObjectFilter::creature().opponent_controls()).optional().resolves_without()], Effect::seq(vec![Effect::ExchangeControl { a: Objects::This, b: Objects::Target(0) }.named("exchanged"), Effect::when(Condition::Not(Box::new(Condition::AmountAtLeast { amount: Amount::named("exchanged"), n: 1 })), Effect::sacrifice(Objects::This))])).with_text("When this creature enters, exchange control of this creature and up to one target creature an opponent controls. If you don't or can't make an exchange, sacrifice this creature. This ability still resolves if its target becomes illegal."))
}
