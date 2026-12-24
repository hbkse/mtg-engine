use crate::helpers::*;
use crate::ids::DRAGONSCALE_GENERAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::*;

// Dragonscale General: At the beginning of your end step, bolster X, where X is the number of tapped creatures you control. (Choose a creature with the least toughness among creatures you control and put X +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRAGONSCALE_GENERAL, "Dragonscale General", "{3}{W}", &["Human", "Warrior"], 2, 3)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::You),
                vec![],
                Effect::bolster(count(ObjectFilter::creature().you_control().tapped(true))),
            )
            .with_text("At the beginning of your end step, bolster X, where X is the number of tapped creatures you control."),
        )
}
