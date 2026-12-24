use crate::helpers::*;
use crate::ids::SPREADING_ROT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spreading Rot: Destroy target land. Its controller loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPREADING_ROT, "Spreading Rot", "{4}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            lose(2, PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
