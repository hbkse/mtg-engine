use crate::helpers::*;
use crate::ids::INCUBATION_DRUID;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Incubation Druid: {T}: Add one mana of any type that a land you control could produce. If this creature has a +1/+1 counter on it, add three mana of that type instead.
// {3}{G}{G}: Adapt 3. (If this creature has no +1/+1 counters on it, put three +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INCUBATION_DRUID,
        "Incubation Druid",
        "{1}{G}",
        &["Elf", "Druid"],
        0,
        2,
    )
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            // Rule 106.7: one type, one or three of it.
            Effect::produce(
                ManaProduce::could_produce(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                    false,
                )
                .with_count(Amount::IfElse {
                    condition: Box::new(Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::attached_self()
                            .with_counter(CounterKind::PlusOnePlusOne),
                    }),
                    then: Box::new(Amount::Fixed(3)),
                    otherwise: Box::new(Amount::Fixed(1)),
                }),
            ),
        )
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{3}{G}{G}"))],
            vec![],
            Effect::adapt(3),
        )
        .with_text("{3}{G}{G}: Adapt 3."),
    )
}
