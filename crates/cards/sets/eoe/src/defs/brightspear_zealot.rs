use crate::ids::BRIGHTSPEAR_ZEALOT;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Brightspear Zealot: Vigilance
// This creature gets +2/+0 as long as you've cast two or more spells this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIGHTSPEAR_ZEALOT,
        "Brightspear Zealot",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::CountEvents {
                event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                window: Window::ThisTurn,
            },
            n: 2,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
