use crate::ids::PROWLER_CLAWED_THIEF;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Prowler, Clawed Thief: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever another Villain you control enters, Prowler connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROWLER_CLAWED_THIEF,
        "Prowler, Clawed Thief",
        "{1}{U}{B}",
        &["Human", "Rogue", "Villain"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Villain")
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::connive(),
        )
        .with_text("Whenever another Villain you control enters, Prowler connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)"),
    )
}
