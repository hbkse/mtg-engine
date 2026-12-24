use crate::ids::VASTWOOD_FORTIFICATION_VASTWOOD_THICKET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Vastwood Fortification: Put a +1/+1 counter on target creature.
// // Vastwood Thicket: This land enters tapped.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        VASTWOOD_FORTIFICATION_VASTWOOD_THICKET,
        "Vastwood Fortification",
        "{G}",
    )
    .spell(
        vec![TargetSpec::creature()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        },
    )
    .with_modal_back_face(
        CardDefinition::land(VASTWOOD_FORTIFICATION_VASTWOOD_THICKET, "Vastwood Thicket")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana(ManaType::Green)),
    )
}
