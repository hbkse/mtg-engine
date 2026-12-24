use crate::helpers::*;
use crate::ids::SCALEGUARD_SENTINELS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Scaleguard Sentinels: As an additional cost to cast this spell, you may reveal a Dragon card from your hand.
// This creature enters with a +1/+1 counter on it if you revealed a Dragon card or controlled a Dragon as you cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCALEGUARD_SENTINELS,
        "Scaleguard Sentinels",
        "{G}{G}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_ability(Ability::OptionalAdditionalCost(Cost::RevealFromHand(
        ObjectFilter::in_zone(FilterZone::Hand).subtype("Dragon"),
    )))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::Any(vec![
            Condition::AdditionalCostPaid,
            Condition::WhenCast(Box::new(you_control_one(
                ObjectFilter::permanent().subtype("Dragon"),
            ))),
        ])),
    }))
}
