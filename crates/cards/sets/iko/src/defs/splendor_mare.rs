use crate::helpers::*;
use crate::ids::SPLENDOR_MARE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Splendor Mare: Lifelink
// Cycling {1}{W}
// When you cycle this card, put a lifelink counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPLENDOR_MARE,
        "Splendor Mare",
        "{2}{W}",
        &["Elk", "Unicorn"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::cycling("{1}{W}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), named("lifelink"), 1),
        )
        .with_text(
            "When you cycle this card, put a lifelink counter on target creature you control.",
        ),
    )
}
