use crate::ids::DREAMSPOILER_WITCHES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dreamspoiler Witches: Flying
// Whenever you cast a spell during an opponent's turn, you may have target creature get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAMSPOILER_WITCHES,
        "Dreamspoiler Witches",
        "{3}{B}",
        &["Faerie", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast(ObjectFilter::spell()),
            Condition::Not(Box::new(Condition::YourTurn)),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::pump(0, -1, -1)),
            },
        )
        .with_text("Whenever you cast a spell during an opponent's turn, you may have target creature get -1/-1 until end of turn."),
    )
}
