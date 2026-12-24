use crate::helpers::*;
use crate::ids::HISOKA_MINAMO_SENSEI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Aggregate;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Hisoka, Minamo Sensei: {2}{U}, Discard a card: Counter target spell if it has the same mana value as the discarded card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HISOKA_MINAMO_SENSEI, "Hisoka, Minamo Sensei", "{2}{U}{U}", &["Human", "Wizard"], 1, 3)
.legendary()
.with_ability(Ability::activated(vec![mana("{2}{U}"), Cost::DiscardCard], vec![TargetSpec::spell()], Effect::when(Condition::AmountEquals { amount: Amount::Minus(Box::new(Amount::Quantity { of: Objects::Target(0), what: Quantity::ManaValue }), Box::new(Amount::Aggregate { over: Objects::DiscardedForCost, what: Aggregate::TotalManaValue })), n: 0 }, Effect::counter(0))).with_text("{2}{U}, Discard a card: Counter target spell if it has the same mana value as the discarded card."))
}
