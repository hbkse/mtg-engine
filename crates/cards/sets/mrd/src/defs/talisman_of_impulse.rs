use crate::helpers::*;
use crate::ids::TALISMAN_OF_IMPULSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Talisman of Impulse: {T}: Add {C}.
// {T}: Add {R} or {G}. This artifact deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TALISMAN_OF_IMPULSE, "Talisman of Impulse", "{2}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(pain_land_mana([ManaType::Red, ManaType::Green]))
}
