use crate::ids::GREEN_SUNS_TWILIGHT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Green Sun's Twilight: Reveal the top X plus one cards of your library. Choose a creature card and/or a land card from among them. Put those cards into your hand and the rest on the bottom of your library in a random order. If X is 5 or more, instead put the chosen cards onto the battlefield or into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let top = Amount::Plus(Box::new(Amount::X), 1);
    let chosen =
        || Objects::Matching(ObjectFilter::card_in_library().among(Objects::named("taken")));
    CardDefinition::sorcery(GREEN_SUNS_TWILIGHT, "Green Sun's Twilight", "{X}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(top.clone()),
            }),
            // A creature card and/or a land card: one or both, not neither.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(top),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Creature, CardType::Land]),
                min: 1,
                max: 2,
                destination: CardDestination::Stay,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![Together::EachMatchesADifferent(vec![
                    ObjectFilter::card_in_library().with_type(CardType::Creature),
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                ])],
            }
            .named("taken"),
            // Ruling: with X 5 or more, both go to the same place, the
            // player's choice.
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 5,
                },
                Effect::ChoiceOf(vec![
                    Effect::PutOntoBattlefield {
                        what: chosen(),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                    Effect::ReturnToHand(chosen()),
                ]),
                Effect::ReturnToHand(chosen()),
            ),
        ]),
    )
}
