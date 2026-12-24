use crate::ids::SANGUINE_BOND;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sanguine Bond: Whenever you gain life, target opponent loses that much life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SANGUINE_BOND, "Sanguine Bond", "{3}{B}{B}").with_ability(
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
