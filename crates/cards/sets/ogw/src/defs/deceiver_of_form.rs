use crate::helpers::*;
use crate::ids::DECEIVER_OF_FORM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Deceiver of Form: At the beginning of combat on your turn, reveal the top card of your library. If a creature card is revealed this way, you may have creatures you control other than this creature become copies of that card until end of turn. You may put that card on the bottom of your library.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        DECEIVER_OF_FORM,
        "Deceiver of Form",
        "{6}{C}",
        &["Eldrazi"],
        8,
        8,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::reveal_top(Amount::Fixed(1)),
                Effect::when(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::BecomeCopy {
                            what: Objects::Matching(creatures_you_control().other()),
                            of: top(),
                            except: Default::default(),
                            keep_this_ability: false,
                            until_end_of_turn: true,
                        }),
                    },
                ),
                Effect::Optional {
                    effect: Box::new(Effect::PutIntoLibrary {
                        what: top(),
                        position: LibraryPosition::Bottom,
                    }),
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, reveal the top card of your library. If a creature card is revealed this way, you may have creatures you control other than this creature become copies of that card until end of turn. You may put that card on the bottom of your library."),
    )
}
