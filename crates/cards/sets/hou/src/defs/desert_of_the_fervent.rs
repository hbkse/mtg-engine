use crate::ids::DESERT_OF_THE_FERVENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Desert of the Fervent: This land enters tapped.
// {T}: Add {R}.
// Cycling {1}{R} ({1}{R}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(DESERT_OF_THE_FERVENT, "Desert of the Fervent")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(Ability::cycling("{1}{R}"))
}
