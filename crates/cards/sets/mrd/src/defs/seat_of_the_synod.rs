use crate::ids::SEAT_OF_THE_SYNOD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::ManaType;

// Seat of the Synod: {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SEAT_OF_THE_SYNOD, "Seat of the Synod")
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
}
