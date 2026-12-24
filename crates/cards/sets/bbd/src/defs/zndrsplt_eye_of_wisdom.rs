use crate::ids::ZNDRSPLT_EYE_OF_WISDOM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::turn::Step;

// Zndrsplt, Eye of Wisdom: Partner with Okaun, Eye of Chaos (When this creature enters, target player may put Okaun into their hand from their library, then shuffle.)
// At the beginning of combat on your turn, flip a coin until you lose a flip.
// Whenever a player wins a coin flip, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZNDRSPLT_EYE_OF_WISDOM,
        "Zndrsplt, Eye of Wisdom",
        "{4}{U}",
        &["Homunculus"],
        1,
        4,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Okaun, Eye of Chaos")
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::flip_coins_until_lost(PlayerRef::Controller),
        )
        .with_text("At the beginning of combat on your turn, flip a coin until you lose a flip."),
    )
    // Rule 705.2: only the player who flips a coin wins or loses it.
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::won_flip(Who::Any, true)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a player wins a coin flip, draw a card."),
    )
}
