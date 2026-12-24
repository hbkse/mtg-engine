use crate::helpers::*;
use crate::ids::THE_BOULDER_READY_TO_RUMBLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// The Boulder, Ready to Rumble: Whenever The Boulder attacks, earthbend X, where X is the number of creatures you control with power 4 or greater. (Target land you control becomes a 0/0 creature with haste that's still a land. Put X +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_BOULDER_READY_TO_RUMBLE,
        "The Boulder, Ready to Rumble",
        "{3}{G}",
        &["Human", "Warrior", "Performer"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![land_you_control()],
            // X is counted as the ability resolves (rule 608.2h).
            Effect::earthbend_by(0, count(creatures_you_control().min_power(4))),
        )
        .with_text("Whenever The Boulder attacks, earthbend X, where X is the number of creatures you control with power 4 or greater."),
    )
}
