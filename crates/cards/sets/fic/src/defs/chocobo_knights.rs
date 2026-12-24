use crate::helpers::*;
use crate::ids::CHOCOBO_KNIGHTS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Chocobo Knights: Whenever you attack, creatures you control with counters on them gain double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHOCOBO_KNIGHTS,
        "Chocobo Knights",
        "{3}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            // Rule 611.2c: the set is fixed as the ability resolves.
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().with_any_counter()),
                Keyword::DoubleStrike,
            ),
        )
        .with_text("Whenever you attack, creatures you control with counters on them gain double strike until end of turn."),
    )
}
