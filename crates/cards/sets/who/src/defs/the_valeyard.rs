use crate::ids::THE_VALEYARD;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// The Valeyard: If an opponent would face a villainous choice, they face that choice an additional time. (They can make the same or different choices.)
// While voting, you may vote an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_VALEYARD,
        "The Valeyard",
        "{2}{U}{B}{R}",
        &["Time Lord", "Noble"],
        4,
        5,
    )
    .legendary()
    // Rule 701.55c.
    .with_ability(Ability::additional_villainous_choice(Who::Opponent))
    // Rule 701.38d.
    .with_ability(Ability::Static(StaticAbility::may_vote_additional_time()))
}
