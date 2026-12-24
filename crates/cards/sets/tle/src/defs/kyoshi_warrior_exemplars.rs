use crate::helpers::*;
use crate::ids::KYOSHI_WARRIOR_EXEMPLARS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Kyoshi Warrior Exemplars: Whenever this creature attacks, if you control eight or more lands, creatures you control get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KYOSHI_WARRIOR_EXEMPLARS,
        "Kyoshi Warrior Exemplars",
        "{3}{G}",
        &["Human", "Warrior", "Ally"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 8),
            vec![],
            pump_team(2, 2),
        )
        .with_text("Whenever this creature attacks, if you control eight or more lands, creatures you control get +2/+2 until end of turn."),
    )
}
