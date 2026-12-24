use crate::helpers::*;
use crate::ids::HIEROPHANT_BIO_TITAN;
use mtg_engine_core::ability::{
    Ability, Cost,
    Keyword::{Reach, Vigilance},
    Restriction, StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hierophant Bio-Titan: Frenzied Metabolism — As an additional cost to cast this spell, you may remove any number of +1/+1 counters from among creatures you control. This spell costs {2} less to cast for each counter removed this way.
// Reach, vigilance, ward {2}
// Titanic — This creature can't be blocked by creatures with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIEROPHANT_BIO_TITAN,
        "Hierophant Bio-Titan",
        "{10}{G}{G}",
        &["Tyranid"],
        12,
        12,
    )
    // Rules 601.2b / 601.2f: "any number" is announced like X (107.3a), and the
    // counters removed reduce the total cost (never the {G}{G}).
    .with_ability(Ability::AdditionalCost(Cost::RemoveCountersFrom {
        from: creatures_you_control(),
        counter: Some(CounterKind::PlusOnePlusOne),
        count: Amount::X,
        one_object: false,
    }))
    .with_ability(Ability::CostsLessBy(Amount::Scaled(Box::new(Amount::X), 2)))
    .with_keywords(&[Reach, Vigilance])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
}
