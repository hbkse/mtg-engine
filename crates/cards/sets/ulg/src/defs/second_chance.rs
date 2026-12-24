use crate::ids::SECOND_CHANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};

// Second Chance: At the beginning of your upkeep, if you have 5 or less life, sacrifice this enchantment and take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SECOND_CHANCE, "Second Chance", "{2}{U}")
.with_ability(Ability::triggered_if(Trigger::your_upkeep(), Condition::Not(Box::new(Condition::AmountAtLeast { amount: Amount::LifeOf(PlayerRef::Controller), n: 6 })), vec![], Effect::seq(vec![Effect::sacrifice(Objects::This), Effect::ExtraTurn { player: PlayerRef::Controller, rules: vec![] }])).with_text("At the beginning of your upkeep, if you have 5 or less life, sacrifice this enchantment and take an extra turn after this one."))
}
