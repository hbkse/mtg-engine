use crate::helpers::*;
use crate::ids::BIRTHING_RITUAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef, Quantity,
    ResolutionCost, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Birthing Ritual: At the beginning of your end step, if you control a creature, look at the top seven cards of your library. Then you may sacrifice a creature. If you do, you may put a creature card with mana value X or less from among those cards onto the battlefield, where X is 1 plus the sacrificed creature's mana value. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let top_seven = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(7)),
    };
    CardDefinition::enchantment(BIRTHING_RITUAL, "Birthing Ritual", "{1}{G}").with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::your_end_step(),
            you_control_one(ObjectFilter::creature()),
            vec![],
            Effect::seq(vec![
                // Rule 608.2c: the cards are looked at before the choice to
                // sacrifice.
                Effect::LookAt {
                    what: top_seven(),
                    player: PlayerRef::Controller,
                },
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: creatures_you_control(),
                    },
                    then: Some(Box::new(Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(7),
                        // Rule 608.2h: the sacrificed creature's mana value
                        // as it last existed on the battlefield.
                        filter: ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .max_mana_value_amount(Amount::Plus(
                                Box::new(Amount::Quantity {
                                    of: Objects::named("paid"),
                                    what: Quantity::ManaValue,
                                }),
                                1,
                            )),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        together: vec![],
                    })),
                    otherwise: Some(Box::new(Effect::PutIntoLibrary {
                        what: top_seven(),
                        position: LibraryPosition::BottomInRandomOrder,
                    })),
                },
            ]),
        )
        .with_text("At the beginning of your end step, if you control a creature, look at the top seven cards of your library. Then you may sacrifice a creature. If you do, you may put a creature card with mana value X or less from among those cards onto the battlefield, where X is 1 plus the sacrificed creature's mana value. Put the rest on the bottom of your library in a random order."),
    )
}
