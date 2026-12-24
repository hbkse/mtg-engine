use crate::helpers::*;
use crate::ids::KINSBAILE_BORDERGUARD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Kinsbaile Borderguard: This creature enters with a +1/+1 counter on it for each other Kithkin you control.
// When this creature dies, create a 1/1 white Kithkin Soldier creature token for each counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINSBAILE_BORDERGUARD,
        "Kinsbaile Borderguard",
        "{1}{W}{W}",
        &["Kithkin", "Soldier"],
        1,
        1,
    )
    // Rule 109.2: any Kithkin permanent counts.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: count(
            ObjectFilter::permanent()
                .subtype("Kithkin")
                .you_control()
                .other(),
        ),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            // Counters of any kind, as it last existed (608.2h).
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("mor", token_ids::KITHKIN_SOLDIER),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::TotalCounters,
                },
            ),
        )
        .with_text("When this creature dies, create a 1/1 white Kithkin Soldier creature token for each counter on it."),
    )
}
