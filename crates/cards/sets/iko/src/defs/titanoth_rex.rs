use crate::helpers::*;
use crate::ids::TITANOTH_REX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Titanoth Rex: Trample
// Cycling {1}{G}
// When you cycle this card, put a trample counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TITANOTH_REX,
        "Titanoth Rex",
        "{7}{G}{G}",
        &["Dinosaur", "Beast"],
        11,
        11,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::cycling("{1}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), named("trample"), 1),
        )
        .with_text(
            "When you cycle this card, put a trample counter on target creature you control.",
        ),
    )
}
