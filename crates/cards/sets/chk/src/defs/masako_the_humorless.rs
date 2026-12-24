use crate::helpers::*;
use crate::ids::MASAKO_THE_HUMORLESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;

// Masako the Humorless: Flash
// Tapped creatures you control can block as though they were untapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASAKO_THE_HUMORLESS,
        "Masako the Humorless",
        "{2}{W}",
        &["Human", "Advisor"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::BlockAsThoughUntapped {
        filter: creatures_you_control().tapped(true),
    }))
}
