use crate::helpers::*;
use crate::ids::GUILTFEEDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Guiltfeeder: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Whenever this creature attacks and isn't blocked, defending player loses 1 life for each card in their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUILTFEEDER, "Guiltfeeder", "{3}{B}{B}", &["Horror"], 0, 4)
    .with_keywords(&[Keyword::Fear])
    .with_ability(Ability::triggered(Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()), vec![], Effect::LoseLife { player: PlayerRef::DefendingPlayer, amount: count(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::DefendingPlayer)) }).with_text("Whenever this creature attacks and isn't blocked, defending player loses 1 life for each card in their graveyard."))
}
