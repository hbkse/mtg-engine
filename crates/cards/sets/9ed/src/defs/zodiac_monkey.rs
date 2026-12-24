use crate::ids::ZODIAC_MONKEY;
use mtg_engine_core::ability::Keyword::Forestwalk;
use mtg_engine_core::card::CardDefinition;

// Zodiac Monkey: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZODIAC_MONKEY, "Zodiac Monkey", "{1}{G}", &["Monkey"], 2, 1)
        .with_keywords(&[Forestwalk])
}
