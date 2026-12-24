use crate::helpers::*;
use crate::ids::HURKYLS_FINAL_MEDITATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Hurkyl's Final Meditation: During turns other than yours, this spell costs {3} more to cast.
// Return all nonland permanents to their owners' hands. End the turn. (Exile all spells and abilities from the stack, including this card. The player whose turn it is discards down to their maximum hand size. Damage wears off, and "this turn" and "until end of turn" effects end.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        HURKYLS_FINAL_MEDITATION,
        "Hurkyl's Final Meditation",
        "{4}{U}{U}{U}",
    )
    .with_ability(Ability::CostsMoreBy(Amount::IfElse {
        condition: Box::new(Condition::Not(Box::new(Condition::YourTurn))),
        then: Box::new(Amount::Fixed(3)),
        otherwise: Box::new(Amount::Fixed(0)),
    }))
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Matching(nonland_permanent())),
            Effect::EndTheTurn,
        ]),
    )
}
