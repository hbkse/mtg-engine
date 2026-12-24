use crate::helpers::*;
use crate::ids::TEARS_OF_RAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Tears of Rage: Cast this spell only during the declare attackers step.
// Attacking creatures you control get +X/+0 until end of turn, where X is the number of attacking creatures. Sacrifice those creatures at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEARS_OF_RAGE, "Tears of Rage", "{2}{R}{R}")
        .with_ability(Ability::CastOnly(Condition::DuringStep(
            Step::DeclareAttackers,
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::call(
                    "raging",
                    Objects::Matching(creatures_you_control().attacking()),
                ),
                Effect::Pump {
                    what: Objects::named("raging"),
                    power: count(ObjectFilter::creature().attacking()),
                    toughness: Amount::Fixed(0),
                },
                at_next_end_step(Effect::sacrifice(Objects::named("raging"))),
            ]),
        )
}
