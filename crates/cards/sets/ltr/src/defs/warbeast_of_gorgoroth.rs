use crate::helpers::*;
use crate::ids::WARBEAST_OF_GORGOROTH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Warbeast of Gorgoroth: Whenever this creature or another creature you control with power 4 or greater dies, amass Orcs 2. (Put two +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARBEAST_OF_GORGOROTH, "Warbeast of Gorgoroth", "{4}{R}", &["Beast"], 5, 4).with_ability(
    Ability::triggered(
        // "Creature" and "with power 4 or greater" are about the other one only.
        Trigger::dies(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::attached_self(),
            creatures_you_control().min_power(4).other(),
        ])),
        vec![],
        Effect::amass_you("Orc", 2),
    )
    .with_text("Whenever this creature or another creature you control with power 4 or greater dies, amass Orcs 2."),
)
}
