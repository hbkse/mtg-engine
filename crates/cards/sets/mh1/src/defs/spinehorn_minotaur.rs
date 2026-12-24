use crate::helpers::*;
use crate::ids::SPINEHORN_MINOTAUR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spinehorn Minotaur: As long as you've drawn two or more cards this turn, this creature has double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINEHORN_MINOTAUR,
        "Spinehorn Minotaur",
        "{2}{R}",
        &["Minotaur", "Berserker"],
        2,
        3,
    )
    .with_ability(self_static(
        drawn_two_this_turn(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
}
