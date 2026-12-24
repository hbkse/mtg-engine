use crate::ids::SOOTHING_OF_SMEAGOL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soothing of Sméagol: Return target nontoken creature to its owner's hand. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOOTHING_OF_SMEAGOL, "Soothing of Sméagol", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().token(false))],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::ring_tempts_you(),
        ]),
    )
}
