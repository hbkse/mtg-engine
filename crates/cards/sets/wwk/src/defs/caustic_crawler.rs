use crate::helpers::*;
use crate::ids::CAUSTIC_CRAWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Caustic Crawler: Landfall — Whenever a land you control enters, you may have target creature get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAUSTIC_CRAWLER, "Caustic Crawler", "{3}{B}{B}", &["Insect"], 4, 3).with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::pump(0, -1, -1)),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may have target creature get -1/-1 until end of turn."),
    )
}
