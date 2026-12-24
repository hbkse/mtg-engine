use crate::ids::GETAWAY_BARREL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Getaway Barrel: When this artifact is put into a graveyard from the battlefield, reveal the top thirteen cards of your library. Put a random creature card from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let top = |n: Amount| Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(n),
    };
    CardDefinition::artifact(GETAWAY_BARREL, "Getaway Barrel", "{3}{R}").with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::attached_self(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::seq(vec![
                Effect::reveal_top(Amount::Fixed(13)),
                Effect::ChooseAtRandom {
                    among: top(Amount::Fixed(13)),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    count: 1,
                }.named("chosen"),
                // X: how many of the thirteen leave (the creature card, if any).
                Effect::SetX(Amount::Aggregate {
                    over: Objects::named("chosen"),
                    what: Aggregate::Count,
                }),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
                Effect::PutIntoLibrary {
                    what: top(Amount::Minus(
                        Box::new(Amount::Fixed(13)),
                        Box::new(Amount::X),
                    )),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("When this artifact is put into a graveyard from the battlefield, reveal the top thirteen cards of your library. Put a random creature card from among them onto the battlefield. Put the rest on the bottom of your library in a random order."),
    )
}
