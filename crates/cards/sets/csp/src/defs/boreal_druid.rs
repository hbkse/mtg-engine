use crate::ids::BOREAL_DRUID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType;

// Boreal Druid: {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOREAL_DRUID, "Boreal Druid", "{G}", &["Elf", "Druid"], 1, 1)
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
