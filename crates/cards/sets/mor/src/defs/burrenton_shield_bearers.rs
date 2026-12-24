use crate::ids::BURRENTON_SHIELD_BEARERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Burrenton Shield-Bearers: Whenever this creature attacks, target creature gets +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURRENTON_SHIELD_BEARERS,
        "Burrenton Shield-Bearers",
        "{4}{W}",
        &["Kithkin", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 0, 3),
        )
        .with_text("Whenever this creature attacks, target creature gets +0/+3 until end of turn."),
    )
}
