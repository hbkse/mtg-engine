use crate::ids::GAME_PLAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Game Plan: Assist (Another player can pay up to {5} of this spell's cost.)
// Each player shuffles their hand and graveyard into their library, then draws seven cards. Exile Game Plan.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GAME_PLAN, "Game Plan", "{5}{U}")
        .with_ability(Ability::assist())
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::PutIntoLibrary {
                        what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(
                            vec![
                                ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                                ObjectFilter::card_in_graveyard()
                                    .owned_by(ControllerFilter::ThatPlayer),
                            ],
                        )),
                        position: LibraryPosition::Shuffled,
                    }),
                },
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(7),
                },
                // Rule 608.2n: exiled as part of its resolution.
                Effect::exile(Objects::This),
            ]),
        )
}
