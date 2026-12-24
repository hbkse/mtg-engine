use crate::ids::ATRAXA_PRAETORS_VOICE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Atraxa, Praetors' Voice: Flying, vigilance, deathtouch, lifelink
// At the beginning of your end step, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATRAXA_PRAETORS_VOICE,
        "Atraxa, Praetors' Voice",
        "{G}{W}{U}{B}",
        &["Phyrexian", "Angel", "Horror"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[
        Keyword::Flying,
        Keyword::Vigilance,
        Keyword::Deathtouch,
        Keyword::Lifelink,
    ])
    .with_ability(
        Ability::triggered(Trigger::your_end_step(), vec![], Effect::Proliferate).with_text(
            "At the beginning of your end step, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)",
        ),
    )
}
