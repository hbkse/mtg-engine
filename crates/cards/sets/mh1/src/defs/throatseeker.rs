use crate::ids::THROATSEEKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Throatseeker: Unblocked attacking Ninjas you control have lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THROATSEEKER,
        "Throatseeker",
        "{2}{B}",
        &["Vampire", "Ninja"],
        3,
        2,
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Ninja")
            .attacking()
            .unblocked()
            .you_control(),
        Keyword::Lifelink,
    ))
}
