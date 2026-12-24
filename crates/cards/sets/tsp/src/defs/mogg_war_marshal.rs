use crate::helpers::*;
use crate::ids::MOGG_WAR_MARSHAL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mogg War Marshal: Echo {1}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters or dies, create a 1/1 red Goblin creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOGG_WAR_MARSHAL,
        "Mogg War Marshal",
        "{1}{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::echo("{1}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::create_tokens(token("tsp", token_ids::GOBLIN_1_1_RED), 1),
        )
        .with_text("When this creature enters or dies, create a 1/1 red Goblin creature token."),
    )
}
