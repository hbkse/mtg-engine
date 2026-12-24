use crate::helpers::*;
use crate::ids::BELANNA_TORRES_SCRAPPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// B'Elanna Torres, Scrapper: Vigilance, trample
// {2}, {T}: Surveil 2, then you may reveal the top card of your library. If an artifact card is revealed this way, draw a card. If you don't draw a card this way, put two +1/+1 counters on B'Elanna Torres.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        BELANNA_TORRES_SCRAPPER,
        "B'Elanna Torres, Scrapper",
        "{1}{U}{R}",
        &["Klingon", "Human", "Artificer"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::surveil(2),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Reveal(top()),
                        Effect::when(
                            Condition::Matches {
                                what: top(),
                                filter: ObjectFilter::card_in_library()
                                    .with_type(CardType::Artifact),
                            },
                            Effect::draw(1).named("drawn"),
                        ),
                    ])),
                },
                // No card drawn this way: nothing revealed, or not an artifact card.
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("drawn"),
                        n: 0,
                    },
                    Effect::plus_one_counters_on_self(2),
                ),
            ]),
        )
        .with_text("{2}, {T}: Surveil 2, then you may reveal the top card of your library. If an artifact card is revealed this way, draw a card. If you don't draw a card this way, put two +1/+1 counters on B'Elanna Torres."),
    )
}
