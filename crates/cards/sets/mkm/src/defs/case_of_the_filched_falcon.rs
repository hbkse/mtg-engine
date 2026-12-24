use crate::helpers::*;
use crate::ids::CASE_OF_THE_FILCHED_FALCON;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Case of the Filched Falcon: When this Case enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// To solve — You control three or more artifacts. (If unsolved, solve at the beginning of your end step.)
// Solved — {2}{U}, Sacrifice this Case: Put four +1/+1 counters on target noncreature artifact. It becomes a 0/0 Bird creature with flying in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::case(CASE_OF_THE_FILCHED_FALCON, "Case of the Filched Falcon", "{U}")
        .with_ability(
            Ability::when_enters(Effect::investigate())
                .with_text("When this Case enters, investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")"),
        )
        .to_solve(
            "You control three or more artifacts.",
            Condition::AmountAtLeast {
                amount: count(ObjectFilter::permanent().with_type(Artifact).you_control()),
                n: 3,
            },
        )
        .solved(
            Ability::activated(
                vec![mana("{2}{U}"), Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(Artifact).not_type(Creature),
                )],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(4),
                    },
                    // Rule 611.2c: an indefinite effect from a resolving
                    // ability.
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![Creature],
                            add_subtypes: vec!["Bird".into()],
                            set_base_pt: Some((0, 0)),
                            add_abilities: vec![Ability::Keyword(Flying)],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("{2}{U}, Sacrifice this Case: Put four +1/+1 counters on target noncreature artifact. It becomes a 0/0 Bird creature with flying in addition to its other types."),
        )
}
