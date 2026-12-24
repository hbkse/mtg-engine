use crate::ids::CAT_WARRIORS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Cat Warriors: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAT_WARRIORS,
        "Cat Warriors",
        "{1}{G}{G}",
        &["Cat", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Forestwalk])
}
