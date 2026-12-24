use crate::helpers::*;
use crate::ids::MERROW_GRIMEBLOTTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Merrow Grimeblotter: {1}{U/B}, {Q}: Target creature gets -2/-0 until end of turn. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERROW_GRIMEBLOTTER,
        "Merrow Grimeblotter",
        "{3}{U/B}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U/B}"), Cost::Untap],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, 0),
        )
        .with_text("{1}{U/B}, {Q}: Target creature gets -2/-0 until end of turn."),
    )
}
