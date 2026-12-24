use crate::ids::MOX_EMERALD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Green;

// Mox Emerald: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOX_EMERALD, "Mox Emerald", "{0}")
        .with_ability(Ability::tap_for_mana(Green))
}
