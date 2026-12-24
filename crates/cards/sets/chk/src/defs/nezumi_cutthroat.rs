use crate::ids::NEZUMI_CUTTHROAT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Keyword::Fear;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Nezumi Cutthroat: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEZUMI_CUTTHROAT,
        "Nezumi Cutthroat",
        "{1}{B}",
        &["Rat", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
