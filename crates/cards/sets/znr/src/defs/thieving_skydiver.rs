use crate::ids::THIEVING_SKYDIVER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Thieving Skydiver: Kicker {X}. X can't be 0. (You may pay an additional {X} as you cast this spell.)
// Flying
// When this creature enters, if it was kicked, gain control of target artifact with mana value X or less. If that artifact is an Equipment, attach it to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THIEVING_SKYDIVER,
        "Thieving Skydiver",
        "{1}{U}",
        &["Merfolk", "Rogue"],
        2,
        1,
    )
    // Rules 702.33a / 107.3a: X is announced with the kicker, and is 0
    // without it; "X can't be 0" is judged with the kicker announced.
    .with_ability(Ability::kicker("{X}"))
    .with_ability(Ability::CastOnly(Condition::Any(vec![
        Condition::Not(Box::new(Condition::Kicked)),
        Condition::AmountAtLeast {
            amount: Amount::X,
            n: 1,
        },
    ])))
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .max_mana_value_amount(Amount::X),
            )],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent()
                            .with(Predicate::Subtype(vec!["Equipment".to_string()])),
                    },
                    Effect::Attach {
                        what: Objects::Target(0),
                        to: Objects::This,
                    },
                ),
            ]),
        )
        .with_text("When this creature enters, if it was kicked, gain control of target artifact with mana value X or less. If that artifact is an Equipment, attach it to this creature."),
    )
}
