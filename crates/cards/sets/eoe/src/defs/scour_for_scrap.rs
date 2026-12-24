use crate::ids::SCOUR_FOR_SCRAP;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scour for Scrap: Choose one or both —
// • Search your library for an artifact card, reveal it, put it into your hand, then shuffle.
// • Return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCOUR_FOR_SCRAP, "Scour for Scrap", "{3}{U}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![],
                    Effect::search_library(
                        ObjectFilter::card_in_library().with_type(Artifact),
                        1,
                        CardDestination::Hand,
                    ),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .with_type(Artifact)
                            .you_control(),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
