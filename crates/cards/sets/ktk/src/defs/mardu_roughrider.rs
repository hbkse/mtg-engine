use crate::ids::MARDU_ROUGHRIDER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mardu Roughrider: Whenever this creature attacks, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARDU_ROUGHRIDER,
        "Mardu Roughrider",
        "{2}{R}{W}{B}",
        &["Orc", "Warrior"],
        5,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever this creature attacks, target creature can't block this turn."),
    )
}
