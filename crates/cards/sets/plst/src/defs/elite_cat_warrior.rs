use crate::ids::ELITE_CAT_WARRIOR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Elite Cat Warrior: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELITE_CAT_WARRIOR,
        "Elite Cat Warrior",
        "{2}{G}",
        &["Cat", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Forestwalk])
}
