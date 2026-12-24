use crate::ids::AVACYNS_PILGRIM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Avacyn's Pilgrim: {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVACYNS_PILGRIM,
        "Avacyn's Pilgrim",
        "{G}",
        &["Human", "Monk"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::White))
}
