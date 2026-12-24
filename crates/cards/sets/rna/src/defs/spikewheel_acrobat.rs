use crate::ids::SPIKEWHEEL_ACROBAT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Spikewheel Acrobat: Spectacle {2}{R} (You may cast this spell for its spectacle cost rather than its mana cost if an opponent lost life this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIKEWHEEL_ACROBAT,
        "Spikewheel Acrobat",
        "{3}{R}",
        &["Human", "Rogue"],
        5,
        2,
    )
    .with_ability(Ability::spectacle("{2}{R}"))
}
