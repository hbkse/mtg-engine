use crate::helpers::*;
use crate::ids::GOBLIN_MARSHAL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Goblin Marshal: Echo {4}{R}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters or dies, create two 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_MARSHAL,
        "Goblin Marshal",
        "{4}{R}{R}",
        &["Goblin", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::echo("{4}{R}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::create_tokens(token("fdn", token_ids::GOBLIN_1_1_RED), 2),
        )
        .with_text("When this creature enters or dies, create two 1/1 red Goblin creature tokens."),
    )
}
