use crate::helpers::*;
use crate::ids::DIVERGENT_EQUATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Divergent Equation: Return up to X target instant and/or sorcery cards from your graveyard to your hand.
// Exile Divergent Equation.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIVERGENT_EQUATION, "Divergent Equation", "{X}{X}{U}").spell(
        vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard()).up_to_x()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::exile(Objects::This),
        ]),
    )
}
