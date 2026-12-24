use crate::helpers::*;
use crate::ids::DESPOIL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Despoil: Destroy target land. Its controller loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DESPOIL, "Despoil", "{3}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            lose(2, PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
