use crate::helpers::*;
use crate::ids::BODY_COUNT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;

// Body Count: Spectacle {B} (You may cast this spell for its spectacle cost rather than its mana cost if an opponent lost life this turn.)
// Draw a card for each creature that died under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BODY_COUNT, "Body Count", "{2}{B}")
        .with_ability(Ability::spectacle("{B}"))
        .spell(
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                // Rule 603.10a: as each last existed on the battlefield.
                count: Amount::count_this_turn(EventFilter::dies(creatures_you_control())),
            },
        )
}
