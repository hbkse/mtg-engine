use crate::ids::KINETIC_OOZE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kinetic Ooze: This creature enters with X +1/+1 counters on it.
// When this creature enters, destroy up to one target artifact or enchantment with mana value X or less. If X is 5 or more, you draw a card. If X is 10 or more, double the number of +1/+1 counters on any number of other target creatures.
pub fn card() -> CardDefinition {
    // Rule 107.3m: the X chosen for the spell it was.
    let x_at_least = |n| Condition::AmountAtLeast {
        amount: Amount::X,
        n,
    };
    CardDefinition::creature(KINETIC_OOZE, "Kinetic Ooze", "{X}{G}", &["Ooze"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                // Rule 603.3d: every target is chosen as it's put on the
                // stack, whatever X is.
                vec![
                    TargetSpec::object(
                        ObjectFilter::permanent()
                            .any_type(&[CardType::Artifact, CardType::Enchantment])
                            .max_mana_value_amount(Amount::X),
                    )
                    .optional(),
                    TargetSpec::creature().other().any_number(),
                ],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    Effect::when(x_at_least(5), Effect::draw(1)),
                    Effect::when(
                        x_at_least(10),
                        Effect::DoubleCounters {
                            on: Objects::Matching(
                                ObjectFilter::creature()
                                    .among_targets()
                                    .other_than_target(0),
                            ),
                            counter: Some(CounterKind::PlusOnePlusOne),
                        },
                    ),
                ]),
            )
            .with_text("When this creature enters, destroy up to one target artifact or enchantment with mana value X or less. If X is 5 or more, you draw a card. If X is 10 or more, double the number of +1/+1 counters on any number of other target creatures."),
        )
}
