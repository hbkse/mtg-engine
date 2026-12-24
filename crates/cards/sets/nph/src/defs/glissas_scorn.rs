use crate::helpers::*;
use crate::ids::GLISSAS_SCORN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glissa's Scorn: Destroy target artifact. Its controller loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLISSAS_SCORN, "Glissa's Scorn", "{1}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            lose(1, PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
