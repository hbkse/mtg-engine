use crate::helpers::*;
use crate::ids::DESOLATION_TWIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Desolation Twin: When you cast this spell, create a 10/10 colorless Eldrazi creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESOLATION_TWIN,
        "Desolation Twin",
        "{10}",
        &["Eldrazi"],
        10,
        10,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::create_tokens(token("bfz", token_ids::ELDRAZI_10_10_COLORLESS), 1),
        )
        .with_text("When you cast this spell, create a 10/10 colorless Eldrazi creature token."),
    )
}
