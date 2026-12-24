use crate::helpers::*;
use crate::ids::SHREWD_NEGOTIATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shrewd Negotiation: Exchange control of target artifact you control and target artifact or creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHREWD_NEGOTIATION, "Shrewd Negotiation", "{4}{U}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            TargetSpec::object(artifact_or_creature().opponent_controls()),
        ],
        Effect::ExchangeControl {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    )
}
