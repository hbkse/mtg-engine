use crate::helpers::*;
use crate::ids::CAT_COLLECTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Cat Collector: When this creature enters, create a Food token. Whenever you gain life for the first time during each of your turns, create a 1/1 white Cat creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAT_COLLECTOR,
        "Cat Collector",
        "{2}{W}",
        &["Human", "Citizen"],
        3,
        2,
    )
    .with_ability(Ability::when_enters(Effect::create_tokens(token("fdn", token_ids::FOOD), 1)).with_text("When this creature enters, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"))
    .with_ability(Ability::triggered_if(
        Trigger::gains_life(Who::You, true),
        Condition::YourTurn,
        vec![],
        Effect::create_tokens(token("fdn", token_ids::CAT_1_1_WHITE), 1),
    ).with_text("Whenever you gain life for the first time during each of your turns, create a 1/1 white Cat creature token."))
}
