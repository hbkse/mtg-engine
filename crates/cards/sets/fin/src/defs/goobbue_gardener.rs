use crate::ids::GOOBBUE_GARDENER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Goobbue Gardener: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOOBBUE_GARDENER,
        "Goobbue Gardener",
        "{1}{G}",
        &["Plant", "Beast"],
        1,
        3,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
}
