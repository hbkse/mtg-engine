use crate::ids::DEFIANT_BLOODLORD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Defiant Bloodlord: Flying
// Whenever you gain life, target opponent loses that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFIANT_BLOODLORD,
        "Defiant Bloodlord",
        "{5}{B}{B}",
        &["Vampire"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever you gain life, target opponent loses that much life."),
    )
}
