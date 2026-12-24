use crate::helpers::*;
use crate::ids::VOID_BECKONER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Void Beckoner: Deathtouch
// Cycling {2}{B}
// When you cycle this card, put a deathtouch counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOID_BECKONER,
        "Void Beckoner",
        "{6}{B}{B}",
        &["Nightmare", "Horror"],
        8,
        8,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::cycling("{2}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), named("deathtouch"), 1),
        )
        .with_text(
            "When you cycle this card, put a deathtouch counter on target creature you control.",
        ),
    )
}
