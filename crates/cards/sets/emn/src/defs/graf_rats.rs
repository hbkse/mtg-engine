use crate::helpers::*;
use crate::ids::{CHITTERING_HOST, GRAF_RATS, MIDNIGHT_SCAVENGERS};
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Graf Rats: At the beginning of combat on your turn, if you both own and control this creature and a creature named Midnight Scavengers, exile them, then meld them into Chittering Host.
// (Melds with Midnight Scavengers.)
pub fn card() -> CardDefinition {
    let scavengers = || ObjectFilter::creature().named("Midnight Scavengers");
    CardDefinition::creature(GRAF_RATS, "Graf Rats", "{1}{B}", &["Rat"], 2, 1)
        .melds_with(MIDNIGHT_SCAVENGERS, CHITTERING_HOST)
        .with_ability(
            // Rules 701.42a / 713.1a; 603.4 intervening "if".
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                you_own_and_control_this_and(scavengers()),
                vec![],
                Effect::meld_with(scavengers().you_own().you_control()),
            )
            .with_text("At the beginning of combat on your turn, if you both own and control this creature and a creature named Midnight Scavengers, exile them, then meld them into Chittering Host."),
        )
}
