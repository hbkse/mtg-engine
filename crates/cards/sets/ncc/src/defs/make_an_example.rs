use crate::ids::MAKE_AN_EXAMPLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Make an Example: Each opponent separates the creatures they control into two piles. For each opponent, you choose one of their piles. Each opponent sacrifices the creatures in their chosen pile. (Piles can be empty.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAKE_AN_EXAMPLE, "Make an Example", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 700.3: they separate them, you choose a pile.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(Effect::separate_piles(
                        CardSource::Matching(ObjectFilter::creature().controlled_by_that_player()),
                        PlayerRef::Controller,
                        CardDestination::Stay,
                        CardDestination::Stay,
                    )),
                }),
            }
            .named("pile"),
            Effect::sacrifice_by(Objects::named("pile"), PlayerRef::EachOpponent),
        ]),
    )
}
