use crate::helpers::*;
use crate::ids::VENGEFUL_REBEL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Vengeful Rebel: Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, target creature an opponent controls gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEFUL_REBEL,
        "Vengeful Rebel",
        "{2}{B}",
        &["Aetherborn", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            revolt(),
            vec![TargetSpec::object(opponents_creature())],
            mtg_engine_core::effect::Effect::pump(0, -3, -3),
        )
        .with_text("Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, target creature an opponent controls gets -3/-3 until end of turn."),
    )
}
