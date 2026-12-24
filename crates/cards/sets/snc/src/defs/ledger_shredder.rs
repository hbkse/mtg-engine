use crate::ids::LEDGER_SHREDDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ledger Shredder: Flying
// Whenever a player casts their second spell each turn, this creature connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEDGER_SHREDDER,
        "Ledger Shredder",
        "{1}{U}",
        &["Bird", "Advisor"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::Any, ObjectFilter::spell(), 2),
            vec![],
            Effect::connive(),
        )
        .with_text("Whenever a player casts their second spell each turn, this creature connives."),
    )
}
