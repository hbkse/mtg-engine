use crate::ids::HATRED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hatred: As an additional cost to cast this spell, pay X life.
// Target creature gets +X/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HATRED, "Hatred", "{3}{B}{B}")
        // Rule 107.3: X is chosen as the additional cost is announced.
        .with_ability(Ability::AdditionalCost(Cost::PayXLife))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::X,
                toughness: Amount::Fixed(0),
            },
        )
}
