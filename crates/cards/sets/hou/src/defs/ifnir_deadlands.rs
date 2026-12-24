use crate::helpers::*;
use crate::ids::IFNIR_DEADLANDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Ifnir Deadlands: {T}: Add {C}.
// {T}, Pay 1 life: Add {B}.
// {2}{B}{B}, {T}, Sacrifice a Desert: Put two -1/-1 counters on target creature an opponent controls. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(IFNIR_DEADLANDS, "Ifnir Deadlands").with_subtypes(&["Desert"])
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(Ability::mana_ability(
        vec![Cost::Tap, Cost::PayLife(1)],
        Effect::add_mana(ManaType::Black),
    ))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}{B}{B}"), Cost::Tap, Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Desert").you_control())],
            vec![TargetSpec::object(opponents_creature())],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 2),
        )
        .with_text("{2}{B}{B}, {T}, Sacrifice a Desert: Put two -1/-1 counters on target creature an opponent controls. Activate only as a sorcery."),
    )
}
