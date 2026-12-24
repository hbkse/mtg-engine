use crate::ids::SHADOW_OF_DOUBT;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Shadow of Doubt: ({U/B} can be paid with either {U} or {B}.)
// Players can't search libraries this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHADOW_OF_DOUBT, "Shadow of Doubt", "{U/B}{U/B}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 113.1b / 701.23: each player, until end of turn.
            Effect::player_gets(
                PlayerRef::EachPlayer,
                StaticAbility::cant_search_libraries(Who::You),
            ),
            Effect::draw(1),
        ]),
    )
}
