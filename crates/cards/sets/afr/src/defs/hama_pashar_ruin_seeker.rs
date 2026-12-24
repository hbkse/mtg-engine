use crate::ids::HAMA_PASHAR_RUIN_SEEKER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hama Pashar, Ruin Seeker: Room abilities of dungeons you own trigger an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAMA_PASHAR_RUIN_SEEKER,
        "Hama Pashar, Ruin Seeker",
        "{1}{W}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .legendary()
    // Rules 603.2d / 309.4c: a dungeon's triggered abilities are its room
    // abilities.
    .with_ability(Ability::Static(StaticAbility::triggers_additional_time(
        ObjectFilter::in_zone(FilterZone::Any)
            .with_type(CardType::Dungeon)
            .you_own(),
    )))
}
