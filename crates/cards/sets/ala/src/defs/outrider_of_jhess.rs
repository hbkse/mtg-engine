use crate::ids::OUTRIDER_OF_JHESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Outrider of Jhess: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OUTRIDER_OF_JHESS,
        "Outrider of Jhess",
        "{3}{U}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::exalted())
}
