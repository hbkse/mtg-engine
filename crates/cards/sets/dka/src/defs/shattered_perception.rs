use crate::ids::SHATTERED_PERCEPTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Shattered Perception: Discard all the cards in your hand, then draw that many cards.
// Flashback {5}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHATTERED_PERCEPTION, "Shattered Perception", "{2}{R}")
        .with_ability(Ability::flashback("{5}{R}"))
        .spell(
            vec![],
            Effect::seq(vec![
                // Rule 608.2h: the hand's size as it resolves.
                Effect::SetX(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    what: Aggregate::Count,
                }),
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                },
            ]),
        )
}
