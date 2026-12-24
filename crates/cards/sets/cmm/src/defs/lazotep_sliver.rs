use crate::helpers::*;
use crate::ids::LAZOTEP_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lazotep Sliver: Sliver creatures you control have afflict 2. (Whenever a creature with afflict 2 becomes blocked, defending player loses 2 life.)
// Whenever a nontoken Sliver you control dies, amass Slivers 2. (Put two +1/+1 counters on an Army you control. It's also a Sliver. If you don't control an Army, create a 0/0 black Sliver Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAZOTEP_SLIVER,
        "Lazotep Sliver",
        "{3}{B}",
        &["Zombie", "Sliver"],
        4,
        4,
    )
    .with_ability(have(
        creatures_you_control().subtype("Sliver"),
        Ability::afflict(2),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .subtype("Sliver")
                    .token(false)
                    .you_control(),
            ),
            vec![],
            Effect::amass_you("Sliver", 2),
        )
        .with_text("Whenever a nontoken Sliver you control dies, amass Slivers 2."),
    )
}
