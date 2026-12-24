use crate::ids::OWLIN_SHIELDMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Owlin Shieldmage: Flying
// Ward—Pay 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OWLIN_SHIELDMAGE,
        "Owlin Shieldmage",
        "{3}{W}{B}",
        &["Bird", "Warlock"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("", 3))
}
