use crate::helpers::*;
use crate::ids::BARTERED_COW;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bartered Cow: When this creature dies and when you discard this card, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARTERED_COW, "Bartered Cow", "{3}{W}", &["Ox"], 3, 3).with_ability(
        // Rule 603.2c: one ability with two trigger events.
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_dies(), Trigger::DiscardThis]),
            vec![],
            Effect::create_tokens(token("eld", token_ids::FOOD), 1),
        )
        .with_text("When this creature dies and when you discard this card, create a Food token."),
    )
}
