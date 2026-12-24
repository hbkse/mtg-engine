use crate::helpers::*;
use crate::ids::DAUNTLESS_UNITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Dauntless Unity: Kicker {1}{W}
// Creatures you control get +1/+1 until end of turn. If this spell was kicked, those creatures get +2/+1 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DAUNTLESS_UNITY, "Dauntless Unity", "{1}{W}")
        .with_ability(Ability::kicker("{1}{W}"))
        .spell(
            vec![],
            Effect::if_else(
                Condition::Kicked,
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(1),
                },
                pump_team(1, 1),
            ),
        )
}
