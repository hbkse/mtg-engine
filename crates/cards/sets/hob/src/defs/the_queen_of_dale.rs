use crate::helpers::*;
use crate::ids::THE_QUEEN_OF_DALE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// The Queen of Dale: Whenever an opponent casts their first noncreature spell each turn, you recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_QUEEN_OF_DALE,
        "The Queen of Dale",
        "{1}{W}",
        &["Human", "Noble"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::Opponent, noncreature_spell(), 1),
            vec![],
            Effect::recruit(),
        )
        .with_text("Whenever an opponent casts their first noncreature spell each turn, you recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)"),
    )
}
