use crate::helpers::*;
use crate::ids::BRANDYWINE_FARMER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Brandywine Farmer: When this creature enters or leaves the battlefield, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRANDYWINE_FARMER,
        "Brandywine Farmer",
        "{2}{G}",
        &["Halfling", "Peasant"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_leaves()]),
            vec![],
            Effect::create_tokens(token("ltr", token_ids::FOOD), 1),
        )
        .with_text("When this creature enters or leaves the battlefield, create a Food token."),
    )
}
