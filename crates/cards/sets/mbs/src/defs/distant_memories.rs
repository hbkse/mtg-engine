use crate::ids::DISTANT_MEMORIES;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Distant Memories: Search your library for a card, exile it, then shuffle. Any opponent may have you put that card into your hand. If no player does, you draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISTANT_MEMORIES, "Distant Memories", "{2}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Exile)
                .named("found"),
            // Rule 608.2d: the opponent decides (two players: the opponent).
            Effect::ChosenBy {
                chooser: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::ReturnToHand(Objects::named("found")),
                    Effect::draw(3),
                ])),
            },
        ]),
    )
}
