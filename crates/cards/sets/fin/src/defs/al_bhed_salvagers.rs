use crate::helpers::*;
use crate::ids::AL_BHED_SALVAGERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Al Bhed Salvagers: Whenever this creature or another creature or artifact you control dies, target opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AL_BHED_SALVAGERS,
        "Al Bhed Salvagers",
        "{2}{B}",
        &["Human", "Artificer", "Warrior"],
        2,
        3,
    )
    .with_ability(
        // Rule 603.10a: judged as it last existed, so the Salvagers
        // themselves (a creature you control) are covered.
        Ability::triggered(
            Trigger::dies(this_or(artifact_or_creature().you_control())),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(1),
                },
                Effect::gain_life(1),
            ]),
        )
        .with_text("Whenever this creature or another creature or artifact you control dies, target opponent loses 1 life and you gain 1 life."),
    )
}
