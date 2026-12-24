use crate::ids::TRIAL_OF_A_TIME_LORD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trial of a Time Lord: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III — Exile target nontoken creature an opponent controls until this Saga leaves the battlefield.
// IV — Starting with you, each player votes for innocent or guilty. If guilty gets more votes, the owner of each card exiled with this Saga puts that card on the bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::saga(TRIAL_OF_A_TIME_LORD, "Trial of a Time Lord", "{1}{W}{W}")
        .with_ability(
            Ability::chapter(
                &[1, 2, 3],
                vec![TargetSpec::object(
                    ObjectFilter::creature().token(false).opponent_controls(),
                )],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("I, II, III — Exile target nontoken creature an opponent controls until this Saga leaves the battlefield."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![],
                Effect::seq(vec![
                    Effect::vote(&["innocent", "guilty"]),
                    Effect::when(
                        Condition::more_votes(1, 0),
                        // Rule 607.2a.
                        Effect::PutIntoLibrary {
                            what: Objects::ExiledWithThis,
                            position: LibraryPosition::BottomArrangedByOwner,
                        },
                    ),
                ]),
            )
            .with_text("IV — Starting with you, each player votes for innocent or guilty. If guilty gets more votes, the owner of each card exiled with this Saga puts that card on the bottom of their library."),
        )
}
