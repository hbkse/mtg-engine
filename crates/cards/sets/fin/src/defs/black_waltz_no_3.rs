use crate::helpers::*;
use crate::ids::BLACK_WALTZ_NO_3;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;

// Black Waltz No. 3: Flying, deathtouch
// Whenever you cast a noncreature spell, Black Waltz No. 3 deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_WALTZ_NO_3,
        "Black Waltz No. 3",
        "{2}{B}{R}",
        &["Wizard"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flying, Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            damage_each_opponent(2),
        )
        .with_text("Whenever you cast a noncreature spell, Black Waltz No. 3 deals 2 damage to each opponent."),
    )
}
