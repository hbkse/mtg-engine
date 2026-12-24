use crate::helpers::*;
use crate::ids::DUTY_BEYOND_DEATH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Duty Beyond Death: As an additional cost to cast this spell, sacrifice a creature.
// Creatures you control gain indestructible until end of turn. Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DUTY_BEYOND_DEATH, "Duty Beyond Death", "{1}{W}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Indestructible,
                ),
                plus_one(Objects::Matching(creatures_you_control()), 1),
            ]),
        )
}
