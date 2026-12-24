use crate::helpers::*;
use crate::ids::SMOKESPEW_INVOKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Smokespew Invoker: {7}{B}: Target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMOKESPEW_INVOKER,
        "Smokespew Invoker",
        "{2}{B}",
        &["Zombie", "Mutant"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{7}{B}")],
            vec![TargetSpec::creature()],
            Effect::pump(0, -3, -3),
        )
        .with_text("{7}{B}: Target creature gets -3/-3 until end of turn."),
    )
}
