use crate::helpers::*;
use crate::ids::SUNDIAL_OF_THE_INFINITE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Sundial of the Infinite: {1}, {T}: End the turn. Activate only during your turn. (Exile all spells and abilities from the stack. Discard down to your maximum hand size. Damage wears off, and "this turn" and "until end of turn" effects end.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SUNDIAL_OF_THE_INFINITE, "Sundial of the Infinite", "{2}")
        .with_ability(
            activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                // Rule 725.1.
                Effect::EndTheTurn,
                false,
                false,
                Some(Condition::YourTurn),
            )
            .with_text("{1}, {T}: End the turn. Activate only during your turn."),
        )
}
