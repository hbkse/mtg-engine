use crate::ids::HORIZON_DRAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Horizon Drake: Flying, protection from lands
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORIZON_DRAKE,
        "Horizon Drake",
        "{1}{U}{U}",
        &["Drake"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
    ))
}
