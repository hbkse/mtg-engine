use crate::helpers::*;
use crate::ids::AVIAN_ODDITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Avian Oddity: Flying
// Cycling {2}{U}
// When you cycle this card, put a flying counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AVIAN_ODDITY, "Avian Oddity", "{3}{U}", &["Bird"], 2, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::cycling("{2}{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::object(creatures_you_control())],
                put_counters(Objects::Target(0), named("flying"), 1),
            )
            .with_text(
                "When you cycle this card, put a flying counter on target creature you control.",
            ),
        )
}
