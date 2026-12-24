use crate::ids::WAX_WANE_WITNESS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Wax-Wane Witness: Flying, vigilance
// Whenever you gain or lose life during your turn, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAX_WANE_WITNESS,
        "Wax-Wane Witness",
        "{3}{W}",
        &["Bat", "Cleric"],
        2,
        4,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::AnyOf(vec![
                    Trigger::gains_life(Who::You, false),
                    Trigger::loses_life(Who::You),
                ])),
                condition: Condition::YourTurn,
            },
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text("Whenever you gain or lose life during your turn, this creature gets +1/+0 until end of turn."),
    )
}
