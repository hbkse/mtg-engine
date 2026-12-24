use crate::ids::THE_MENDING_OF_DOMINARIA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// The Mending of Dominaria: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Mill two cards, then you may return a creature card from your graveyard to your hand.
// III — Return all land cards from your graveyard to the battlefield, then shuffle your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_MENDING_OF_DOMINARIA, "The Mending of Dominaria", "{3}{G}{G}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(2),
                    },
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            )
            .with_text("I, II — Mill two cards, then you may return a creature card from your graveyard to your hand."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::put_onto_battlefield(Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Land)
                            .you_own(),
                    )),
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                        position: LibraryPosition::Shuffled,
                    },
                ]),
            )
            .with_text("III — Return all land cards from your graveyard to the battlefield, then shuffle your graveyard into your library."),
        )
}
