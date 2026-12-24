use crate::ids::VOLTAIC_SERVANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Voltaic Servant: At the beginning of your end step, untap target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLTAIC_SERVANT,
        "Voltaic Servant",
        "{2}",
        &["Construct"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("At the beginning of your end step, untap target artifact."),
    )
}
