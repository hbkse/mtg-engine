use crate::ids::KOZILEKS_TRANSLATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Kozilek's Translator: Devoid (This card has no color.)
// Pay 1 life: Add {C}. Activate only once each turn. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOZILEKS_TRANSLATOR,
        "Kozilek's Translator",
        "{4}{B}",
        &["Eldrazi", "Drone"],
        3,
        5,
    )
    .devoid()
    .with_ability(
        Ability::mana_ability(
            vec![Cost::PayLife(1)],
            Effect::add_mana(ManaType::Colorless),
        )
        .activate_only_once_each_turn(),
    )
}
