use crate::ids::SPARK_DOUBLE;
use mtg_engine_core::ability::{Ability, CopyCountersIf, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Spark Double: You may have this creature enter as a copy of a creature or planeswalker you control, except it enters with an additional +1/+1 counter on it if it's a creature, it enters with an additional loyalty counter on it if it's a planeswalker, and it isn't legendary.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPARK_DOUBLE, "Spark Double", "{3}{U}", &["Illusion"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::permanent()
                .any_type(&[CardType::Creature, CardType::Planeswalker])
                .you_control(),
            except: CopyExceptions {
                not_legendary: true,
                counters_if: vec![
                    (
                        CopyCountersIf::CopyIs(CardType::Creature),
                        CounterKind::PlusOnePlusOne,
                        1,
                    ),
                    (
                        CopyCountersIf::CopyIs(CardType::Planeswalker),
                        CounterKind::Loyalty,
                        1,
                    ),
                ],
                ..Default::default()
            },
            then: None,
        }))
}
