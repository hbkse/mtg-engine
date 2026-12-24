use crate::helpers::*;
use crate::ids::BALEFUL_STARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Baleful Stare: Target opponent reveals their hand. You draw a card for each Mountain and red card in it.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::sorcery(BALEFUL_STARE, "Baleful Stare", "{2}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            // Rule 701.20a: revealing shows the cards to every player.
            Effect::Reveal(Objects::Matching(hand())),
            // A red Mountain counts once.
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(
                    hand().any_of(vec![any().subtype("Mountain"), any().color(Color::Red)]),
                ),
            },
        ]),
    )
}
