use crate::ids::CABARETTI_ASCENDANCY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Cabaretti Ascendancy: At the beginning of your upkeep, look at the top card of your library. If it's a creature or planeswalker card, you may reveal it and put it into your hand. If you don't put the card into your hand, you may put it on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CABARETTI_ASCENDANCY, "Cabaretti Ascendancy", "{R}{G}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(1),
                        filter: ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .with_type(CardType::Planeswalker),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    // Nothing moved: the card is still on top of the library.
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::named("taken"),
                            n: 0,
                        },
                        Effect::Optional {
                            effect: Box::new(Effect::PutIntoLibrary {
                                what: Objects::TopOfLibrary {
                                    of: PlayerRef::Controller,
                                    count: Box::new(Amount::Fixed(1)),
                                },
                                position: LibraryPosition::Bottom,
                            }),
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, look at the top card of your library. If it's a creature or planeswalker card, you may reveal it and put it into your hand. If you don't put the card into your hand, you may put it on the bottom of your library."),
        )
}
