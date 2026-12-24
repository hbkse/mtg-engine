use crate::helpers::pump_team;
use crate::ids::KARLOV_WATCHDOG;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Karlov Watchdog: Vigilance
// Permanents your opponents control can't be turned face up during your turn.
// Whenever you attack with three or more creatures, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KARLOV_WATCHDOG, "Karlov Watchdog", "{3}{W}", &["Dog"], 3, 2)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::Static(StaticAbility::Conditional {
            condition: Condition::YourTurn,
            ability: Box::new(StaticAbility::Restriction {
                filter: ObjectFilter::permanent().opponent_controls(),
                restriction: Restriction::CantBeTurnedFaceUp,
            }),
        }))
        .with_ability(
            Ability::triggered(Trigger::attack(Who::You, 3), vec![], pump_team(1, 1))
                .with_text("Whenever you attack with three or more creatures, creatures you control get +1/+1 until end of turn."),
        )
}
