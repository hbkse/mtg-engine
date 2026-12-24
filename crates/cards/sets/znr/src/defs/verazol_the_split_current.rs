use crate::ids::VERAZOL_THE_SPLIT_CURRENT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Verazol, the Split Current: Verazol enters with a +1/+1 counter on it for each mana spent to cast it.
// Whenever you cast a kicked spell, you may remove two +1/+1 counters from Verazol. If you do, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VERAZOL_THE_SPLIT_CURRENT,
        "Verazol, the Split Current",
        "{X}{G}{U}",
        &["Serpent"],
        0,
        0,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaSpentToCast,
        },
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().kicked()),
            vec![],
            Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(2),
                        },
                        Effect::copy_spell(Objects::Triggering),
                    ])),
                },
        )
        .with_text("Whenever you cast a kicked spell, you may remove two +1/+1 counters from Verazol. If you do, copy that spell. You may choose new targets for the copy."),
    )
}
