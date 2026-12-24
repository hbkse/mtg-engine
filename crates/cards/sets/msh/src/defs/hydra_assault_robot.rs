use crate::ids::HYDRA_ASSAULT_ROBOT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// HYDRA Assault Robot: Whenever another Villain and/or artifact you control enters, this creature deals 1 damage to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYDRA_ASSAULT_ROBOT,
        "HYDRA Assault Robot",
        "{1}{R}",
        &["Robot", "Villain"],
        1,
        3,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().other().any_of(vec![
                ObjectFilter::permanent().subtype("Villain"),
                ObjectFilter::permanent().with_type(Artifact),
            ])),
            vec![TargetSpec::opponent()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever another Villain and/or artifact you control enters, this creature deals 1 damage to target opponent."),
    )
}
