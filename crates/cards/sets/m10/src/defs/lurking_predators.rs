use crate::ids::LURKING_PREDATORS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lurking Predators: Whenever an opponent casts a spell, reveal the top card of your library. If it's a creature card, put it onto the battlefield. Otherwise, you may put that card on the bottom of your library.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(LURKING_PREDATORS, "Lurking Predators", "{4}{G}{G}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    },
                    Effect::PutOntoBattlefield {
                        what: top(),
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::PutIntoLibrary {
                            what: top(),
                            position: LibraryPosition::Bottom,
                        }),
                    },
                ),
            ]),
        )
        .with_text("Whenever an opponent casts a spell, reveal the top card of your library. If it's a creature card, put it onto the battlefield. Otherwise, you may put that card on the bottom of your library."),
    )
}
