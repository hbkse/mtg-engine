use crate::ids::KAMAHL_PIT_FIGHTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Kamahl, Pit Fighter: Haste (This creature can attack and {T} as soon as it comes under your control.)
// {T}: Kamahl deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMAHL_PIT_FIGHTER,
        "Kamahl, Pit Fighter",
        "{4}{R}{R}",
        &["Human", "Barbarian"],
        6,
        1,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
        )
        .with_text("{T}: Kamahl deals 3 damage to any target."),
    )
}
