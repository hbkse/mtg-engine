use crate::ids::ELVEN_FARSIGHT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Elven Farsight: Scry 3, then you may reveal the top card of your library. If a creature card is revealed this way, draw a card.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::sorcery(ELVEN_FARSIGHT, "Elven Farsight", "{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::scry(3),
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Reveal(top()),
                    Effect::when(
                        Condition::Matches {
                            what: top(),
                            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                        },
                        Effect::draw(1),
                    ),
                ])),
            },
        ]),
    )
}
