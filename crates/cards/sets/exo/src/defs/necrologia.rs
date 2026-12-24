use crate::ids::NECROLOGIA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Necrologia: Cast this spell only during your end step.
// As an additional cost to cast this spell, pay X life.
// Draw X cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NECROLOGIA, "Necrologia", "{3}{B}{B}")
        .with_ability(Ability::CastOnly(Condition::All(vec![
            Condition::YourTurn,
            Condition::DuringStep(Step::End),
        ])))
        // Rule 107.3: X is chosen as the additional cost is announced.
        .with_ability(Ability::AdditionalCost(Cost::PayXLife))
        .spell(
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        )
}
