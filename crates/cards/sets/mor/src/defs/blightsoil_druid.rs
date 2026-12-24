use crate::ids::BLIGHTSOIL_DRUID;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Blightsoil Druid: {T}, Pay 1 life: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIGHTSOIL_DRUID,
        "Blightsoil Druid",
        "{1}{B}",
        &["Elf", "Druid"],
        1,
        2,
    )
    .with_ability(Ability::mana_ability(
        vec![Cost::Tap, Cost::PayLife(1)],
        Effect::add_mana(ManaType::Green),
    ))
}
