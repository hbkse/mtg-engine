use crate::ids::CATHEDRAL_OF_WAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Colorless;

// Cathedral of War: This land enters tapped.
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(CATHEDRAL_OF_WAR, "Cathedral of War")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::exalted())
        .with_ability(Ability::tap_for_mana(Colorless))
}
