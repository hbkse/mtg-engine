use crate::helpers::*;
use crate::ids::VICTORIOUS_DESTRUCTION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Victorious Destruction: Destroy target artifact or land. Its controller loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VICTORIOUS_DESTRUCTION, "Victorious Destruction", "{4}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            lose(1, PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
