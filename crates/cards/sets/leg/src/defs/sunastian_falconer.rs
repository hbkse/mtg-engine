use crate::helpers::*;
use crate::ids::SUNASTIAN_FALCONER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Sunastian Falconer: {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNASTIAN_FALCONER,
        "Sunastian Falconer",
        "{3}{R}{G}",
        &["Human", "Shaman"],
        4,
        4,
    )
    .legendary()
    .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Fixed(
        vec![ManaType::Colorless; 2],
    ))))
}
