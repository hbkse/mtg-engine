use crate::helpers::*;
use crate::ids::GRASPING_DUNES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Grasping Dunes: {T}: Add {C}.
// {1}, {T}, Sacrifice this land: Put a -1/-1 counter on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(GRASPING_DUNES, "Grasping Dunes").with_subtypes(&["Desert"])
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("{1}, {T}, Sacrifice this land: Put a -1/-1 counter on target creature. Activate only as a sorcery."),
    )
}
