use crate::ids::FIRE_OMEN_CRANE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fire-Omen Crane: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever this creature attacks, it deals 1 damage to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_OMEN_CRANE,
        "Fire-Omen Crane",
        "{3}{R}{R}",
        &["Bird", "Spirit"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever this creature attacks, it deals 1 damage to target creature an opponent controls."),
    )
}
