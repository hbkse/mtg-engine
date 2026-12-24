use crate::helpers::*;
use crate::ids::STRENGTH_OF_NIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Strength of Night: Kicker {B}
// Creatures you control get +1/+1 until end of turn. If this spell was kicked, Zombie creatures you control get an additional +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STRENGTH_OF_NIGHT, "Strength of Night", "{2}{G}")
        .with_ability(Ability::kicker("{B}"))
        .spell(
            vec![],
            Effect::seq(vec![
                pump_team(1, 1),
                Effect::when(
                    Condition::Kicked,
                    Effect::Pump {
                        what: Objects::Matching(creatures_you_control().subtype("Zombie")),
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(2),
                    },
                ),
            ]),
        )
}
