use crate::helpers::*;
use crate::ids::TEZZERET_MASTER_OF_METAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tezzeret, Master of Metal: +1: Reveal cards from the top of your library until you reveal an artifact card. Put that card into your hand and the rest on the bottom of your library in a random order.
// −3: Target opponent loses life equal to the number of artifacts you control.
// −8: Gain control of all artifacts and creatures target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TEZZERET_MASTER_OF_METAL,
        "Tezzeret, Master of Metal",
        "{4}{U}{B}",
        "Tezzeret",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: None,
            },
        )
        .with_text("+1: Reveal cards from the top of your library until you reveal an artifact card. Put that card into your hand and the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
            },
        )
        .with_text("−3: Target opponent loses life equal to the number of artifacts you control."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![TargetSpec::opponent()],
            Effect::GainControl {
                what: Objects::Matching(
                    artifact_or_creature().controlled_by(mtg_engine_core::target::ControllerFilter::TargetPlayer(0)),
                ),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text("−8: Gain control of all artifacts and creatures target opponent controls."),
    )
}
