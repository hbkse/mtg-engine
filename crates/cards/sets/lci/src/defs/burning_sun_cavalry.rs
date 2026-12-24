use crate::helpers::*;
use crate::ids::BURNING_SUN_CAVALRY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Burning Sun Cavalry: Whenever this creature attacks or blocks while you control a Dinosaur, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    let dinosaur = || you_control_one(ObjectFilter::permanent().subtype("Dinosaur").you_control());
    CardDefinition::creature(
        BURNING_SUN_CAVALRY,
        "Burning Sun Cavalry",
        "{1}{R}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::While {
                    trigger: Box::new(Trigger::this_attacks()),
                    condition: dinosaur(),
                },
                Trigger::While {
                    trigger: Box::new(Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    }),
                    condition: dinosaur(),
                },
            ]),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever this creature attacks or blocks while you control a Dinosaur, this creature gets +1/+1 until end of turn."),
    )
}
