use crate::helpers::*;
use crate::ids::HOVEL_HURLER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hovel Hurler: This creature enters with two -1/-1 counters on it.
// {R/W}{R/W}, Remove a counter from this creature: Another target creature you control gets +1/+0 and gains flying until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOVEL_HURLER,
        "Hovel Hurler",
        "{3}{R/W}{R/W}",
        &["Giant", "Warrior"],
        6,
        7,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        activated(
            vec![
                mana("{R/W}{R/W}"),
                Cost::remove_counters_from(ObjectFilter::attached_self(), None, 1),
            ],
            vec![TargetSpec::object(creatures_you_control().other())],
            pump_and_grant(0, 1, 0, Keyword::Flying),
            true,
            false,
            None,
        )
        .with_text("{R/W}{R/W}, Remove a counter from this creature: Another target creature you control gets +1/+0 and gains flying until end of turn. Activate only as a sorcery."),
    )
}
