use crate::ids::SCURRILOUS_SENTRY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Scurrilous Sentry: Menace
// Whenever this creature enters or attacks, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCURRILOUS_SENTRY,
        "Scurrilous Sentry",
        "{3}{B}",
        &["Human", "Knight", "Rogue"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::connive(),
        )
        .with_text("Whenever this creature enters or attacks, it connives."),
    )
}
