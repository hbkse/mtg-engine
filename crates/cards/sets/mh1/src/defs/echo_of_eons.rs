use crate::ids::ECHO_OF_EONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Echo of Eons: Each player shuffles their hand and graveyard into their library, then draws seven cards.
// Flashback {2}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ECHO_OF_EONS, "Echo of Eons", "{4}{U}{U}")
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
            ]),
        )
        .with_ability(Ability::flashback("{2}{U}"))
}
