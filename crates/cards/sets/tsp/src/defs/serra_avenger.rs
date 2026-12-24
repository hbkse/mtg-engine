use crate::ids::SERRA_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};

// Serra Avenger: You can't cast Serra Avenger during your first, second, or third turns of the game.
// Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(SERRA_AVENGER, "Serra Avenger", "{W}{W}", &["Angel"], 3, 3)
        // Rule 604.6: it works from wherever the card is cast. Your first
        // three turns are your turns while you've taken three or fewer.
        .with_ability(Ability::CastOnly(Condition::Any(vec![
            Condition::Not(Box::new(Condition::YourTurn)),
            Condition::AmountAtLeast {
                amount: Amount::TurnsTaken(PlayerRef::Controller),
                n: 4,
            },
        ])))
        .with_keywords(&[Flying, Vigilance])
}
