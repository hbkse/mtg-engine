use crate::helpers::*;
use crate::ids::JORAGA_INVOCATION;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Joraga Invocation: Each creature you control gets +3/+3 until end of turn and must be blocked this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JORAGA_INVOCATION, "Joraga Invocation", "{4}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
            },
            Effect::restrict(
                Objects::Matching(creatures_you_control()),
                Restriction::must_be_blocked_if_able(),
            ),
        ]),
    )
}
