use crate::helpers::*;
use crate::ids::HOODED_HORROR;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Hooded Horror: This creature can't be blocked as long as defending player controls the most creatures or is tied for the most.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOODED_HORROR, "Hooded Horror", "{4}{B}", &["Horror"], 4, 4)
        .with_ability(self_static(
            // Two players: the player it attacks is your opponent, who
            // controls the most creatures, or is tied for the most, with at
            // least as many as you.
            Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(count(ObjectFilter::creature().opponent_controls())),
                    Box::new(count(creatures_you_control())),
                ),
                n: 0,
            },
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBeBlocked,
            },
        ))
}
