use crate::helpers::*;
use crate::ids::PROMPTO_ARGENTUM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Prompto Argentum: Haste
// Selfie Shot — Whenever you cast a noncreature spell, if at least four mana was spent to cast it, create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROMPTO_ARGENTUM,
        "Prompto Argentum",
        "{1}{R}",
        &["Human", "Scout"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::casts(Who::You, noncreature_spell()),
            Condition::AmountAtLeast {
                amount: mana_spent_on(Objects::Triggering),
                n: 4,
            },
            vec![],
            Effect::create_tokens(token("fin", token_ids::TREASURE), 1),
        )
        .with_text("Selfie Shot — Whenever you cast a noncreature spell, if at least four mana was spent to cast it, create a Treasure token."),
    )
}
