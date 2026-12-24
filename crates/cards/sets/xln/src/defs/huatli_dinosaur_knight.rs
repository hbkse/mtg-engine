use crate::helpers::*;
use crate::ids::HUATLI_DINOSAUR_KNIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Huatli, Dinosaur Knight: +2: Put two +1/+1 counters on up to one target Dinosaur you control.
// −3: Target Dinosaur you control deals damage equal to its power to target creature you don't control.
// −7: Dinosaurs you control get +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    let dinosaur = || ObjectFilter::permanent().subtype("Dinosaur").you_control();
    CardDefinition::planeswalker(
        HUATLI_DINOSAUR_KNIGHT,
        "Huatli, Dinosaur Knight",
        "{4}{R}{W}",
        "Huatli",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::object(dinosaur()).optional()],
            put_counters(
                Objects::Target(0),
                mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                2,
            ),
        )
        .with_text("+2: Put two +1/+1 counters on up to one target Dinosaur you control."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![
                TargetSpec::object(dinosaur()),
                TargetSpec::object(opponents_creature()),
            ],
            deals_its(0, 1, Quantity::Power),
        )
        .with_text("−3: Target Dinosaur you control deals damage equal to its power to target creature you don't control."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::Pump {
                what: Objects::Matching(dinosaur()),
                power: Amount::Fixed(4),
                toughness: Amount::Fixed(4),
            },
        )
        .with_text("−7: Dinosaurs you control get +4/+4 until end of turn."),
    )
}
