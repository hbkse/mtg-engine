use crate::helpers::*;
use crate::ids::GALVANIC_ITERATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Galvanic Iteration: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.
// Flashback {1}{U}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GALVANIC_ITERATION, "Galvanic Iteration", "{U}{R}")
        .with_ability(Ability::flashback("{1}{U}{R}"))
        .spell(
            vec![],
            // Rule 603.7a: a delayed triggered ability; 707.10c: the copy
            // may get new targets.
            Effect::delayed(
                DelayedAt::YouNextCast(instant_or_sorcery_spell()),
                Effect::copy_spell(Objects::Triggering),
            )
            .this_turn(),
        )
}
