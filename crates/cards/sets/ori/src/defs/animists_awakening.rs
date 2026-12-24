use crate::helpers::*;
use crate::ids::ANIMISTS_AWAKENING;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Animist's Awakening: Reveal the top X cards of your library. Put all land cards from among them onto the battlefield tapped and the rest on the bottom of your library in a random order.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, untap those lands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANIMISTS_AWAKENING, "Animist's Awakening", "{X}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 701.20a: the cards are revealed.
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::X),
            }),
            // "All land cards": every match is taken (the minimum is capped
            // at the candidates).
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::X),
                filter: ObjectFilter::card_in_library().with_type(Land),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            }
            .named("taken"),
            // Spell mastery: checked as the spell resolves.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(instant_or_sorcery_in_your_graveyard()),
                    n: 2,
                },
                Effect::Untap(Objects::named("taken")),
            ),
        ]),
    )
}
