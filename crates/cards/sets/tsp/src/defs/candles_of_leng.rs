use crate::helpers::*;
use crate::ids::CANDLES_OF_LENG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, SharedQuality};

// Candles of Leng: {4}, {T}: Reveal the top card of your library. If it has the same name as a card in your graveyard, put it into your graveyard. Otherwise, draw a card.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::artifact(CANDLES_OF_LENG, "Candles of Leng", "{2}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with(Predicate::Shares {
                            quality: SharedQuality::Name,
                            with: Box::new(ObjectFilter::card_in_graveyard().you_own()),
                            same_controller: false,
                            with_each: false,
                        }),
                    },
                    Effect::PutIntoGraveyard(top()),
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("{4}, {T}: Reveal the top card of your library. If it has the same name as a card in your graveyard, put it into your graveyard. Otherwise, draw a card."),
    )
}
