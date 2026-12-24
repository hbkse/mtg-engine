use crate::helpers::*;
use crate::ids::SHEFET_DUNES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Shefet Dunes: {T}: Add {C}.
// {T}, Pay 1 life: Add {W}.
// {2}{W}{W}, {T}, Sacrifice a Desert: Creatures you control get +1/+1 until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHEFET_DUNES, "Shefet Dunes").with_subtypes(&["Desert"])
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(Ability::mana_ability(
        vec![Cost::Tap, Cost::PayLife(1)],
        Effect::add_mana(ManaType::White),
    ))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}{W}{W}"), Cost::Tap, Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Desert").you_control())],
            vec![],
            pump_team(1, 1),
        )
        .with_text("{2}{W}{W}, {T}, Sacrifice a Desert: Creatures you control get +1/+1 until end of turn. Activate only as a sorcery."),
    )
}
