use crate::ids::ABSTRACT_PERFORMANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Abstract Performance: Exile the top four cards of your library in a face-down pile, then exile the top four cards of your library in a face-up pile. An opponent chooses one of those piles. Put that pile into your graveyard. Look at the cards in the other pile. You may cast a spell from among them without paying its mana cost. Put the rest into your hand.
pub fn card() -> CardDefinition {
    let four = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(4)),
    };
    // What's left in exile of the pile the opponent didn't choose, once the
    // chosen one is in the graveyard.
    let other_pile = || {
        Objects::Matching(ObjectFilter::card_in_exile().any_of(vec![
            ObjectFilter::card_in_exile().among(Objects::named("face down")),
            ObjectFilter::card_in_exile().among(Objects::named("face up")),
        ]))
    };
    CardDefinition::sorcery(ABSTRACT_PERFORMANCE, "Abstract Performance", "{5}{U}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 406.3 / 700.3: nobody sees the first pile's cards.
            Effect::ExileFaceDown(four()).named("face down"),
            Effect::exile(four()).named("face up"),
            Effect::ChoosePile {
                piles: [Objects::named("face down"), Objects::named("face up")],
                chooser: PlayerRef::EachOpponent,
                chosen: CardDestination::Graveyard,
                other: CardDestination::Stay,
                add_to_chosen: false,
            },
            Effect::LookAt {
                what: other_pile(),
                player: PlayerRef::Controller,
            },
            // Rule 608.2g.
            Effect::may_cast(other_pile(), true).casting_spells(ObjectFilter::spell()),
            Effect::ReturnToHand(other_pile()),
        ]),
    )
}
