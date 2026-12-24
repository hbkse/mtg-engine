use crate::helpers::*;
use crate::ids::TOME_ANIMA;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Tome Anima: This creature can't be blocked as long as you've drawn two or more cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOME_ANIMA, "Tome Anima", "{3}{U}", &["Spirit"], 3, 3).with_ability(
        self_static(
            drawn_two_this_turn(),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBeBlocked,
            },
        ),
    )
}
