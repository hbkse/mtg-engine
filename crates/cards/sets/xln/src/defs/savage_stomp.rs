use crate::helpers::*;
use crate::ids::SAVAGE_STOMP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Savage Stomp: This spell costs {2} less to cast if it targets a Dinosaur you control.
// Put a +1/+1 counter on target creature you control. Then that creature fights target creature you don't control. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAVAGE_STOMP, "Savage Stomp", "{2}{G}")
        // Rule 601.2f: judged with the chosen targets.
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::permanent().you_control().subtype("Dinosaur"),
            }),
        })
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creature()),
            ],
            Effect::seq(vec![
                plus_counter(0),
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            ]),
        )
}
