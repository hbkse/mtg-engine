use crate::ids::TEMPORAL_CASCADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Temporal Cascade: Choose one —
// • Each player shuffles their hand and graveyard into their library.
// • Each player draws seven cards.
// Entwine {2} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEMPORAL_CASCADE, "Temporal Cascade", "{5}{U}{U}")
        .with_ability(Ability::entwine("{2}"))
        .modal(vec![
            (
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::PutIntoLibrary {
                        what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(
                            vec![
        ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
        ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer),
    ],
                        )),
                        position: LibraryPosition::Shuffled,
                    }),
                },
            ),
            (
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(7),
                },
            ),
        ])
}
