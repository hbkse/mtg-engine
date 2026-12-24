use crate::helpers::*;
use crate::ids::DELTA_BLOODFLIES;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Delta Bloodflies: Flying
// Whenever this creature attacks, if you control a creature with a counter on it, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DELTA_BLOODFLIES, "Delta Bloodflies", "{1}{B}", &["Insect"], 1, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_attacks(),
                you_control_one(creatures_you_control().with_any_counter()),
                vec![],
                lose(1, PlayerRef::EachOpponent),
            )
            .with_text("Whenever this creature attacks, if you control a creature with a counter on it, each opponent loses 1 life."),
        )
}
