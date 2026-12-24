use crate::helpers::*;
use crate::ids::RAMPAGING_YAO_GUAI;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// Rampaging Yao Guai: Vigilance, trample
// This creature enters with X +1/+1 counters on it.
// When this creature enters, destroy any number of target artifacts and/or enchantments with total mana value X or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAMPAGING_YAO_GUAI, "Rampaging Yao Guai", "{X}{G}{G}{G}", &["Bear", "Mutant"], 2, 2)
        .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::object(artifact_or_enchantment())
                        .any_number()
                        // Rule 107.3m: X as this permanent's spell was cast.
                        .together(Together::TotalManaValueAtMost(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::ValueOfX,
                        })),
                ],
                Effect::Destroy(Objects::EachTarget),
            )
            .with_text("When this creature enters, destroy any number of target artifacts and/or enchantments with total mana value X or less."),
        )
}
