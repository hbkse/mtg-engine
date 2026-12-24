use crate::ids::MOX_PEARL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::White;

// Mox Pearl: {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOX_PEARL, "Mox Pearl", "{0}")
        .with_ability(Ability::tap_for_mana(White))
}
