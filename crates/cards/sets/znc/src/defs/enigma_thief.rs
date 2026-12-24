use crate::helpers::*;
use crate::ids::ENIGMA_THIEF;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Enigma Thief: Prowl {3}{U} (You may cast this spell for its prowl cost if you dealt combat damage to a player this turn with a Sphinx or Rogue.)
// Flying
// When this creature enters, for each opponent, return up to one target nonland permanent that player controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENIGMA_THIEF, "Enigma Thief", "{5}{U}{U}", &["Sphinx", "Rogue"], 5, 5)
        .with_ability(Ability::prowl("{3}{U}"))
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // Two players: the one opponent's permanent.
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent())
                    .opponent_controls()
                    .optional()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this creature enters, for each opponent, return up to one target nonland permanent that player controls to its owner's hand."),
        )
}
