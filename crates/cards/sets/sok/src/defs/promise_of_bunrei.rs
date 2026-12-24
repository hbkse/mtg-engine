use crate::helpers::*;
use crate::ids::PROMISE_OF_BUNREI;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Promise of Bunrei: When a creature you control dies, sacrifice this enchantment. If you do, create four 1/1 colorless Spirit creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PROMISE_OF_BUNREI, "Promise of Bunrei", "{2}{W}")
.with_ability(Ability::triggered(Trigger::dies(creatures_you_control()), vec![], Effect::seq(vec![
    Effect::sacrifice(Objects::This).named("sacrificed"),
    Effect::when(Condition::AmountAtLeast { amount: Amount::named("sacrificed"), n: 1 }, Effect::create_tokens(token("sok", token_ids::SPIRIT_1_1_COLORLESS), 4)),
])).with_text("When a creature you control dies, sacrifice this enchantment. If you do, create four 1/1 colorless Spirit creature tokens."))
}
