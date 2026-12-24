use crate::helpers::*;
use crate::ids::INTREPID_TENDERFOOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Intrepid Tenderfoot: {3}: Put a +1/+1 counter on this creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTREPID_TENDERFOOT,
        "Intrepid Tenderfoot",
        "{1}{G}",
        &["Insect", "Citizen"],
        2,
        2,
    )
    .with_ability(
        Ability::activated_sorcery(vec![mana("{3}")], vec![], plus_one(Objects::This, 1))
            .with_text("{3}: Put a +1/+1 counter on this creature. Activate only as a sorcery."),
    )
}
