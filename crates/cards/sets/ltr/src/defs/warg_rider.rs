use crate::helpers::*;
use crate::ids::WARG_RIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Warg Rider: Menace
// Other Orcs and Goblins you control have menace.
// At the beginning of combat on your turn, amass Orcs 2. (Put two +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARG_RIDER,
        "Warg Rider",
        "{4}{B}",
        &["Orc", "Warrior"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .with(Predicate::Subtype(strings(&["Orc", "Goblin"])))
            .you_control()
            .other(),
        Keyword::Menace,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::amass_you("Orc", 2),
        )
        .with_text("At the beginning of combat on your turn, amass Orcs 2."),
    )
}
