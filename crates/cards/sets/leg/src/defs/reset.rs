use crate::ids::RESET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Reset: Cast this spell only during an opponent's turn after their upkeep step.
// Untap all lands you control.
// Rule 503.2: with several upkeep steps, "after their upkeep step"
// is once the first one has ended.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESET, "Reset", "{U}{U}")
        .with_ability(Ability::CastOnly(Condition::All(vec![
            Condition::Not(Box::new(Condition::YourTurn)),
            Condition::AfterUpkeep,
        ])))
        .spell(
            vec![],
            Effect::Untap(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(mtg_engine_core::card::CardType::Land)
                    .you_control(),
            )),
        )
}
