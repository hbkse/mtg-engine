use crate::ids::JESKA_WARRIOR_ADEPT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Jeska, Warrior Adept: First strike, haste
// {T}: Jeska deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JESKA_WARRIOR_ADEPT,
        "Jeska, Warrior Adept",
        "{2}{R}{R}",
        &["Human", "Barbarian", "Warrior"],
        3,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: Jeska deals 1 damage to any target."),
    )
}
