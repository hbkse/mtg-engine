use crate::helpers::*;
use crate::ids::DESECRATED_EARTH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Desecrated Earth: Destroy target land. Its controller discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DESECRATED_EARTH, "Desecrated Earth", "{4}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            discard_for(1, PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
