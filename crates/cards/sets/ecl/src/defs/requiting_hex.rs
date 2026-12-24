use crate::ids::REQUITING_HEX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Requiting Hex: As an additional cost to cast this spell, you may blight 1. (You may put a -1/-1 counter on a creature you control.)
// Destroy target creature with mana value 2 or less. If this spell's additional cost was paid, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REQUITING_HEX, "Requiting Hex", "{B}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::blight(1)))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().max_mana_value(2),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::when(Condition::AdditionalCostPaid, Effect::gain_life(2)),
            ]),
        )
}
