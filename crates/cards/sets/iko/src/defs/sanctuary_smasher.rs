use crate::helpers::*;
use crate::ids::SANCTUARY_SMASHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sanctuary Smasher: First strike
// Cycling {2}{R}
// When you cycle this card, put a first strike counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANCTUARY_SMASHER,
        "Sanctuary Smasher",
        "{4}{R}{R}",
        &["Rhino", "Beast"],
        6,
        4,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::cycling("{2}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), named("first strike"), 1),
        )
        .with_text(
            "When you cycle this card, put a first strike counter on target creature you control.",
        ),
    )
}
