use crate::ids::MORLUN_DEVOURER_OF_SPIDERS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Morlun, Devourer of Spiders: Lifelink
// Morlun enters with X +1/+1 counters on him.
// When Morlun enters, he deals X damage to target opponent.
pub fn card() -> CardDefinition {
    // Rule 107.3m: the X of the spell he was.
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::ValueOfX,
    };
    CardDefinition::creature(
        MORLUN_DEVOURER_OF_SPIDERS,
        "Morlun, Devourer of Spiders",
        "{X}{B}{B}",
        &["Vampire", "Villain"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: x(),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: x(),
            },
        )
        .with_text("When Morlun enters, he deals X damage to target opponent."),
    )
}
