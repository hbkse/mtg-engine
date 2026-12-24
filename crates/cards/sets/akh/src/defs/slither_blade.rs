use crate::ids::SLITHER_BLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Slither Blade: This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLITHER_BLADE,
        "Slither Blade",
        "{U}",
        &["Snake", "Rogue"],
        1,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
