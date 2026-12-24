use crate::helpers::*;
use crate::ids::BRISTLEBANE_OUTRIDER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Bristlebane Outrider: This creature can't be blocked by creatures with power 2 or less.
// As long as another creature entered the battlefield under your control this turn, this creature gets +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRISTLEBANE_OUTRIDER,
        "Bristlebane Outrider",
        "{3}{G}",
        &["Kithkin", "Knight"],
        3,
        5,
    )
    // Rule 509.1b: a restriction on blocking it.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
    .with_ability(self_static(
        // Rule 110.2: under your control as it entered.
        Condition::happened_this_turn(
            EventFilter::enters(ObjectFilter::creature().other()).by(Who::You),
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
