use crate::ids::DAPPER_SHIELDMATE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Dapper Shieldmate: This creature enters with a shield counter on it. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// During your turn, this creature gets +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAPPER_SHIELDMATE,
        "Dapper Shieldmate",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::shield(),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
