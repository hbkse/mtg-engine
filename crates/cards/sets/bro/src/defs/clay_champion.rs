use crate::ids::CLAY_CHAMPION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Clay Champion: This creature enters with three +1/+1 counters on it for each {G}{G} spent to cast it.
// When this creature enters, choose up to two other target creatures you control. For each {W}{W} spent to cast this creature, put a +1/+1 counter on each of them.
pub fn card() -> CardDefinition {
    let pairs = |kind: ManaType| Amount::DividedBy {
        of: Box::new(Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaOfTypeSpentToCast(kind),
        }),
        divisor: 2,
        round_up: false,
    };
    CardDefinition::creature(CLAY_CHAMPION, "Clay Champion", "{X}{4}", &["Construct"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: mtg_engine_core::target::ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Scaled(Box::new(pairs(ManaType::Green)), 3),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()
                    .you_control()
                    .other()
                    .up_to(Amount::Fixed(2))],
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: pairs(ManaType::White),
                },
            )
            .with_text("When this creature enters, choose up to two other target creatures you control. For each {W}{W} spent to cast this creature, put a +1/+1 counter on each of them."),
        )
}
