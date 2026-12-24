use crate::helpers::*;
use crate::ids::SPARKSPITTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sparkspitter: {R}, {T}, Discard a card: Create a 3/1 red Elemental creature token named Spark Elemental. It has trample, haste, and "At the beginning of the end step, sacrifice this token."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPARKSPITTER,
        "Sparkspitter",
        "{2}{R}",
        &["Elemental", "Spellshaper"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::create_tokens(token("uma", token_ids::SPARK_ELEMENTAL), 1),
        )
        .with_text("{R}, {T}, Discard a card: Create a 3/1 red Elemental creature token named Spark Elemental. It has trample, haste, and \"At the beginning of the end step, sacrifice this token.\""),
    )
}
