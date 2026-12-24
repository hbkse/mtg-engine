use crate::helpers::*;
use crate::ids::TIDY_CONCLUSION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tidy Conclusion: Destroy target creature. You gain 1 life for each artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TIDY_CONCLUSION, "Tidy Conclusion", "{3}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
            },
        ]),
    )
}
