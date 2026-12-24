use crate::ids::DREAM_SPOILERS;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dream Spoilers: Flying
// Whenever you cast a spell during an opponent's turn, up to one target creature an opponent controls gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAM_SPOILERS,
        "Dream Spoilers",
        "{3}{B}",
        &["Faerie", "Warlock"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::you_cast(ObjectFilter::spell())),
                condition: Condition::Not(Box::new(Condition::YourTurn)),
            },
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls()).optional()],
            Effect::pump(0, -1, -1),
        )
        .with_text("Whenever you cast a spell during an opponent's turn, up to one target creature an opponent controls gets -1/-1 until end of turn."),
    )
}
