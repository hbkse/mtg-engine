use crate::ids::DISCOVER_THE_IMPOSSIBLE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Discover the Impossible: Look at the top five cards of your library. Exile one of them face down and put the rest on the bottom of your library in a random order. You may cast the exiled card without paying its mana cost if it's an instant spell with mana value 2 or less. If you don't, put that card into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISCOVER_THE_IMPOSSIBLE, "Discover the Impossible", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::ExileFaceDown,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            }
            .named("taken"),
            // Rules 601.2b-c / 716.3: "an instant spell with mana value 2 or
            // less" is the spell as proposed (an Adventure, a split card's
            // half, a modal double-faced card's face), not the card.
            Effect::may_cast(Objects::named("taken"), true)
                .casting_spells(ObjectFilter::spell().with_type(CardType::Instant))
                .cast_mana_value_at_most(Amount::Fixed(2)),
            // Rule 400.7: a card that was cast is a new object, so only a
            // card still exiled is put into the hand.
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::card_in_exile().among(Objects::named("taken")),
            )),
        ]),
    )
}
