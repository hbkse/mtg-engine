use crate::ids::PSYCHIC_SURGERY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Psychic Surgery: Whenever an opponent shuffles their library, you may look at the top two cards of that library. You may exile one of those cards. Then put the rest on top of that library in any order.
pub fn card() -> CardDefinition {
    let their_top = |count: i32| Objects::TopOfLibrary {
        of: PlayerRef::Triggering,
        count: Box::new(Amount::Fixed(count)),
    };
    CardDefinition::enchantment(PSYCHIC_SURGERY, "Psychic Surgery", "{1}{U}").with_ability(
        Ability::triggered(
            Trigger::shuffles(Who::Opponent),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // Rule 701.20e: a private look, for you alone.
                    Effect::LookAt {
                        what: their_top(2),
                        player: PlayerRef::Controller,
                    },
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibraryOf {
                            of: PlayerRef::Triggering,
                            count: 2,
                        },
                        filter: ObjectFilter::card_in_library(),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Exile,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    // Rule 401.4: with none exiled, the two cards go back on
                    // top in the order you choose; with one exiled, the
                    // other is simply on top.
                    Effect::If {
                        condition: Condition::Not(Box::new(Condition::Matches {
                            what: Objects::named("taken"),
                            filter: ObjectFilter::in_zone(FilterZone::Exile),
                        })),
                        then: Box::new(Effect::PutIntoLibrary {
                            what: their_top(2),
                            position: LibraryPosition::TopInAnyOrder,
                        }),
                        otherwise: None,
                    },
                ])),
            },
        )
        .with_text("Whenever an opponent shuffles their library, you may look at the top two cards of that library. You may exile one of those cards. Then put the rest on top of that library in any order."),
    )
}
