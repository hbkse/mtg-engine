use crate::ids::STREAM_OF_CONSCIOUSNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Stream of Consciousness: Target player shuffles up to four target cards from their graveyard into their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STREAM_OF_CONSCIOUSNESS, "Stream of Consciousness", "{1}{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![
                TargetSpec::player(),
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
                )
                .up_to(Amount::Fixed(4)),
            ],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::card_in_graveyard().among_targets()),
                    position: LibraryPosition::Top,
                },
                // Rule 701.24d: they shuffle even with no card.
                Effect::Shuffle {
                    player: PlayerRef::Target(0),
                },
            ]),
        )
}
