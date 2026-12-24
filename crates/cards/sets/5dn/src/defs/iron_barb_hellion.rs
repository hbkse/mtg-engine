use crate::ids::IRON_BARB_HELLION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Iron-Barb Hellion: Haste
// This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_BARB_HELLION,
        "Iron-Barb Hellion",
        "{5}{R}",
        &["Hellion", "Beast"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
