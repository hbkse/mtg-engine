use crate::helpers::*;
use crate::ids::TESAK_JUDITHS_HELLHOUND;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Tesak, Judith's Hellhound: Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as it has a +1/+1 counter on it.)
// Other Dogs you control have unleash.
// Creatures you control with counters on them have haste.
// Whenever Tesak attacks, add {R} for each attacking creature.
pub fn card() -> CardDefinition {
    let other_dogs = || {
        ObjectFilter::permanent()
            .subtype("Dog")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        TESAK_JUDITHS_HELLHOUND,
        "Tesak, Judith's Hellhound",
        "{3}{R}",
        &["Elemental", "Dog"],
        3,
        3,
    )
    .legendary()
    .unleash()
    // Rule 702.98a: unleash is two static abilities.
    .with_ability(have(other_dogs(), Ability::Static(StaticAbility::Unleash)))
    .with_ability(have(
        other_dogs(),
        Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().with_counter(CounterKind::PlusOnePlusOne),
            },
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBlock,
            },
        ),
    ))
    .with_ability(Ability::grant(
        creatures_you_control().with_any_counter(),
        Keyword::Haste,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::produce(ManaProduce::Per {
                mana: ManaType::Red,
                filter: ObjectFilter::creature().attacking(),
            }),
        )
        .with_text("Whenever Tesak attacks, add {R} for each attacking creature."),
    )
}
