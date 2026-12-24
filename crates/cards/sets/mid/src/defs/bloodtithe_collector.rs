use crate::helpers::*;
use crate::ids::BLOODTITHE_COLLECTOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayerRef};

// Bloodtithe Collector: Flying. When this creature enters, if an opponent lost life this turn, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODTITHE_COLLECTOR,
        "Bloodtithe Collector",
        "{4}{B}",
        &["Vampire", "Noble"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered_if(
        Trigger::this_enters(),
        Condition::opponent_lost_life_this_turn(),
        vec![],
        discard_for(1, PlayerRef::EachOpponent),
    ).with_text("When this creature enters, if an opponent lost life this turn, each opponent discards a card."))
}
