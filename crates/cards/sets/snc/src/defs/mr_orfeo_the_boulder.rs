use crate::ids::MR_ORFEO_THE_BOULDER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mr. Orfeo, the Boulder: Whenever you attack, double target creature's power until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MR_ORFEO_THE_BOULDER,
        "Mr. Orfeo, the Boulder",
        "{1}{B}{R}{G}",
        &["Rhino", "Warrior"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        // Rule 701.10a: doubling gives +X/+0, X its power as the effect begins.
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::creature()],
            Effect::double_power(Objects::Target(0)),
        )
        .with_text("Whenever you attack, double target creature's power until end of turn."),
    )
}
